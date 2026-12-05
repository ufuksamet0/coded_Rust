"""Minimal deterministic screen reader for isolated application PTY tests."""
import codecs
import unicodedata

class Screen:
    def __init__(self, cols=120, rows=36):
        self.cols, self.rows = cols, rows
        self.cells = [[' '] * cols for _ in range(rows)]
        self.x = self.y = 0
        self.state = 'text'
        self.escape = ''
        self.decoder = codecs.getincrementaldecoder('utf8')('replace')
    def feed(self, data):
        for ch in self.decoder.decode(data):
            if self.state == 'esc':
                if ch == '[':
                    self.state, self.escape = 'csi', ''
                elif ch == ']':
                    self.state = 'osc'
                else:
                    self.state = 'text'
                continue
            if self.state == 'osc':
                if ch == '\x07': self.state = 'text'
                elif ch == '\x1b': self.state = 'osc-end'
                continue
            if self.state == 'osc-end':
                self.state = 'text' if ch == '\\' else 'osc'
                continue
            if self.state == 'csi':
                if '@' <= ch <= '~':
                    values = self.escape.lstrip('?').split(';')
                    args = [int(s) if s.isdigit() else 0 for s in values]
                    n = (args[0] if args else 0) or 1
                    if ch in ('H', 'f'):
                        self.y = max(0, min(self.rows-1, n-1))
                        self.x = max(0, min(self.cols-1, (args[1] if len(args)>1 else 1)-1))
                    elif ch == 'G': self.x = max(0, min(self.cols-1, n-1))
                    elif ch == 'A': self.y = max(0, self.y-n)
                    elif ch == 'B': self.y = min(self.rows-1, self.y+n)
                    elif ch == 'C': self.x = min(self.cols-1, self.x+n)
                    elif ch == 'D': self.x = max(0, self.x-n)
                    elif ch == 'J' and args[0] in (2,3): self.cells = [[' ']*self.cols for _ in range(self.rows)]
                    elif ch == 'K':
                        start = 0 if args[0] in (1,2) else self.x
                        end = self.cols if args[0] in (0,2) else self.x+1
                        self.cells[self.y][start:end] = [' '] * (end-start)
                    self.state = 'text'
                else: self.escape += ch
                continue
            if ch == '\x1b': self.state = 'esc'
            elif ch == '\r': self.x = 0
            elif ch == '\n': self.y = min(self.rows-1, self.y+1)
            elif ch >= ' ' and not unicodedata.combining(ch):
                width = 2 if unicodedata.east_asian_width(ch) in ('W','F') else 1
                if 0 <= self.x < self.cols and 0 <= self.y < self.rows:
                    self.cells[self.y][self.x] = ch
                    if width == 2 and self.x + 1 < self.cols: self.cells[self.y][self.x + 1] = ''
                self.x += width
    def text(self): return '\n'.join(''.join(row).rstrip() for row in self.cells)

