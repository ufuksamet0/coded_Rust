# Coded

An open-source, model-agnostic AI coding assistant for the terminal and desktop.

## Features

- **Terminal-first TUI** – A full-screen dashboard built with Ink 8 + React 19: header tabs, a live right rail (tools, technologies, project, context, resources), card-style messages and a status bar
- **Cross-platform desktop app** – Electron + React with native feel on macOS, Windows, Linux
- **One palette, two UIs** – Shared colour tokens (`@coded/core/theme`) drive the terminal and the desktop app
- **Model-agnostic** – Plug in your own API keys for OpenAI, Anthropic, Google, Meta, OpenRouter, or local models (Ollama, LM Studio, etc.)
- **Two modes**:
  - **Build** – Full agent: reads, writes, and runs commands
  - **Plan** – Read-only analysis; asks before commands
- **File operations** – Read, write, edit, list, glob, grep
- **Command execution** – Run shell commands with approval
- **Session persistence** – Resume conversations across restarts, fork a branch with `/fork`
- **Permission system** – Allow once, always allow, or deny tool actions; review a pending change in `$EDITOR`
- **Live footer** – token rate, context usage bar, last tool duration; `/usage` adds totals, cost and a sparkline
- **Command palette** – `/` opens a searchable panel with categories, Turkish synonyms, typo tolerance, recent-first ranking and a scrolling selection
- **Secure API key storage** – Electron safeStorage on desktop, 0600 file permissions on CLI

## Quick Start

### Prerequisites

- Node.js ≥ 20
- pnpm ≥ 9

### Installation

```bash
# Clone and install
git clone https://github.com/ufuksamet0/coded.git
cd coded
pnpm install

# Build all packages
pnpm run build

# Link the CLI globally (optional, enables the `coded` command)
pnpm --filter @coded/cli link --global
# ...or run without linking:
pnpm --filter @coded/cli start

# Run Desktop app
pnpm --filter @coded/desktop dev
```

### Configuration

1. Run `coded init` to create a project config at `.coded/config.json`
2. Run `coded` to start the TUI
3. Press `/keys` to add your API keys, or set environment variables:
   - `OPENAI_API_KEY`
   - `ANTHROPIC_API_KEY`
   - `GEMINI_API_KEY`
   - `META_API_KEY` (Meta Muse models)
   - `OPENROUTER_API_KEY` (OpenRouter: Claude, GPT, Gemini, DeepSeek, Qwen and more)
   - `OLLAMA_HOST` (for local models, default: `http://127.0.0.1:11434/v1`)

### Usage

```bash
# Interactive TUI
coded

# Start with a prompt
coded "add a test for the login function"

# Non-interactive (headless)
coded -p "explain the auth module" --json

# Pipe input
cat file.ts | coded -p "review this code"

# Use a specific model
coded -m anthropic/claude-sonnet-4-5

# Use plan mode (read-only)
coded --mode plan
```

## Project Structure

```
coded/
├── packages/
│   ├── core/          # Agent runtime, providers, tools, config, permissions
│   ├── cli/           # Terminal TUI (Ink + React)
│   └── desktop/       # Desktop app (Electron + React + Vite)
├── pnpm-workspace.yaml
└── package.json
```

## Commands

| Command | Description |
|---------|-------------|
| `coded` | Start interactive TUI |
| `coded "prompt"` | Start with initial prompt |
| `coded -p "prompt"` | Headless mode, print response |
| `coded init` | Write project config |
| `coded models` | List available models |
| `coded doctor` | Check configuration |

### TUI Layout

The terminal UI is a fixed dashboard rather than a scrolling log:

- **Header** – brand, section tabs, active model and mode
- **Transcript** – user and assistant cards with timestamps, tool rows with diffs and output
- **Right rail** – enabled tools for the current mode, project technologies, git branch,
  context usage and live CPU / RAM, sampled every two seconds
- **Composer** – rounded input with `/` command and `@` file completion
- **Status bar** – ready state, project, mode, stack and context bar (segments hide on narrow terminals)

The rail appears at 104 columns and 26 rows or wider; below that the transcript takes the full width.
Heartbeat text (hints, stack, last tool) is dropped before anything is allowed to wrap.

## TUI Keybindings

| Key | Action |
|-----|--------|
| `Enter` | Send message |
| `Ctrl+J` | New line |
| `↑/↓` | History navigation |
| `/` | Command palette: search by name, description or Turkish synonym (`/tema`, `/anahtar`); `↑↓` browse, `Tab` fill, `Enter` run |
| `@` | File mentions with a live mini preview |
| `Shift+Tab` | Switch mode |
| `Alt+D` | Expand / collapse tool output |
| `PgUp` / `PgDn` | Scroll the transcript |
| `Alt+2` / `Alt+3` / `Alt+4` | Models / sessions / help |
| `Ctrl+P` | Pause after the current tool finishes |
| `Ctrl+C` | Stop / clear / exit |
| `Ctrl+L` | Clear screen |
| `Esc` | Close overlay |

Inside an approval prompt: `y` allow once, `a` always this session, `n` deny, `d` expand the diff, `e` open the pending change in `$EDITOR`. Dangerous commands require typing `evet` (or `yes`) before they run; `Ctrl+E` opens the editor in that mode.

### Slash Commands

| Command | Description |
|---------|-------------|
| `/help` | Show help |
| `/mode [build\|plan]` | Switch mode |
| `/model <provider/model>` | Switch model (sadece bağlı sağlayıcıların modelleri) |
| `/providers` | Sağlayıcıları listele, bağla, bağlantıyı kes |
| `/keys` | API anahtarlarını yönet (/providers için alias) |
| `/clear` | Clear conversation |
| `/compact` | Compact context |
| `/init` | Write AGENTS.md |
| `/sessions` | List sessions |
| `/resume [id]` | Resume session |
| `/fork` | Branch the current session into a new one |
| `/usage` | Token totals, estimated cost, per-turn sparkline |
| `/verbose` | Expand or collapse tool output |
| `/theme [dark\|light]` | Switch color theme (persisted) |
| `/exit` | Exit |

## Configuration

### Global Config (`~/.coded/config.json`)

```json
{
  "model": "anthropic/claude-sonnet-4-5",
  "providers": {
    "anthropic": {
      "apiKey": "env:ANTHROPIC_API_KEY",
      "baseURL": "env:ANTHROPIC_BASE_URL"
    },
    "openai": {
      "apiKey": "env:OPENAI_API_KEY",
      "baseURL": "env:OPENAI_BASE_URL"
    },
    "google": {
      "apiKey": "env:GEMINI_API_KEY",
      "baseURL": "env:GOOGLE_GENERATIVE_AI_BASE_URL"
    },
    "openrouter": {
      "type": "openai",
      "apiKey": "env:OPENROUTER_API_KEY",
      "baseURL": "https://openrouter.ai/api/v1"
    },
    "local": {
      "type": "openai",
      "apiKey": "local",
      "baseURL": "env:OLLAMA_HOST",
      "enabled": true
    }
  },
  "modes": {
    "custom": {
      "name": "Custom",
      "description": "Custom mode",
      "prompt": "Custom instructions...",
      "tools": ["read_file", "list_dir"],
      "permissions": {
        "read": "allow",
        "write": "ask",
        "shell": "ask",
        "network": "deny"
      }
    }
  },
  "permissions": {
    "allow": ["read_file", "list_dir"],
    "deny": ["rm -rf"]
  },
  "limits": {
    "maxSteps": 40,
    "maxOutputChars": 60000,
    "commandTimeoutMs": 120000,
    "contextTokens": 128000
  },
  "ui": {
    "theme": "dark",
    "showTokenUsage": true
  }
}
```

### Project Config (`.coded/config.json`)

Project-specific overrides for permissions, modes, and limits. Commit this to share with your team.

```json
{
  "$schema": "https://coded.dev/config.schema.json",
  "permissions": {
    "allow": ["read_file", "list_dir", "glob", "grep"],
    "deny": []
  },
  "limits": {
    "maxSteps": 40
  }
}
```

## Model Providers

| Provider | Type | Environment Variable | Default Base URL | Notes |
|----------|------|---------------------|------------------|-------|
| OpenAI | openai | OPENAI_API_KEY | https://api.openai.com/v1 | GPT-5, GPT-4.1, o-serisi |
| Anthropic | anthropic | ANTHROPIC_API_KEY | https://api.anthropic.com | Opus, Sonnet, Haiku |
| Google | google | GEMINI_API_KEY | https://generativelanguage.googleapis.com/v1beta | Gemini 2.5 Pro/Flash |
| Ollama | openai | OLLAMA_HOST | http://127.0.0.1:11434/v1 | Yerel modeller (opt-in) |
| OpenRouter | openai | OPENROUTER_API_KEY | https://openrouter.ai/api/v1 | Tek anahtarla 100+ model |
| Meta | openai | META_API_KEY | https://api.meta.ai/v1 | Muse Spark/Ember/Wonder |
| DeepSeek | openai | DEEPSEEK_API_KEY | https://api.deepseek.com/v1 | Chat & Reasoner |
| xAI | openai | XAI_API_KEY | https://api.x.ai/v1 | Grok 4, Grok Code |
| Groq | openai | GROQ_API_KEY | https://api.groq.com/openai/v1 | Hızlı Llama, Qwen, Kimi |
| Mistral | openai | MISTRAL_API_KEY | https://api.mistral.ai/v1 | Large, Codestral, Devstral |
| Together AI | openai | TOGETHER_API_KEY | https://api.together.xyz/v1 | Açık modeller |
| Cerebras | openai | CEREBRAS_API_KEY | https://api.cerebras.ai/v1 | Wafer-scale inference |
| Fireworks | openai | FIREWORKS_API_KEY | https://api.fireworks.ai/inference/v1 | Açık modeller |
| Perplexity | openai | PERPLEXITY_API_KEY | https://api.perplexity.ai | Sonar modeller (web aramalı) |
| Cohere | openai | COHERE_API_KEY | https://api.cohere.ai/compatibility/v1 | Command A, R+ |
| Moonshot | openai | MOONSHOT_API_KEY | https://api.moonshot.ai/v1 | Kimi K2 |
| Z.ai | openai | ZAI_API_KEY | https://api.z.ai/api/paas/v4 | GLM-4.6 |
| Alibaba/Qwen | openai | DASHSCOPE_API_KEY | https://dashscope-intl.aliyuncs.com/compatible-mode/v1 | Qwen3 Coder |
| AI21 | openai | AI21_API_KEY | https://api.ai21.com/studio/v1 | Jamba uzun bağlam |
| SambaNova | openai | SAMBANOVA_API_KEY | https://api.sambanova.ai/v1 | Hızlı Llama/DeepSeek |
| Nebius | openai | NEBIUS_API_KEY | https://api.studio.nebius.ai/v1 | Avrupa uç noktası |
| Novita | openai | NOVITA_API_KEY | https://api.novita.ai/v3/openai | DeepSeek/Qwen |
| Hyperbolic | openai | HYPERBOLIC_API_KEY | https://api.hyperbolic.xyz/v1 | Dağıtık çıkarım |
| NVIDIA | openai | NVIDIA_API_KEY | https://integrate.api.nvidia.com/v1 | Nemotron, DeepSeek |
| GitHub Models | openai | GITHUB_TOKEN | https://models.github.ai/inference | GitHub token ile |

`type` is forgiving: a provider id is accepted as an alias, so `type: "meta"`,
`type: "openrouter"` or `type: "ollama"` all load as the OpenAI-compatible
client. A missing `type` falls back to the provider key, and an unrecognised
value only fails when that provider is actually used — it no longer rejects the
whole config file.

**Bağlantı mantığı:**
- Bulut sağlayıcılar: API anahtarı varsa (config veya env) bağlı sayılır
- Yerel sağlayıcılar (Ollama, LM Studio, vb.): `enabled: true` ile **açıkça etkinleştirilmeli**; varsayılan baseURL tek başına "bağlı" sayılmaz
- Bağlantı kesme: `enabled: false` yazar ve `apiKey` silinir; bu sayede `env:` anahtarları da etkisiz hale gelir

**Model listesi:** `/model` ve model picker **yalnızca bağlı sağlayıcıların** modellerini gösterir. Tüm katalog `/providers` panelinde görünür.

OpenRouter is a first-class provider: it is already in `DEFAULT_PROVIDERS`, so a
single key unlocks models from several vendors. Model ids keep the vendor
prefix and follow `openrouter/vendor/model`:

```bash
coded -m openrouter/anthropic/claude-sonnet-4.5
coded -m openrouter/qwen/qwen3-coder
coded -m openrouter/openai/gpt-5
```

The model picker lists a curated OpenRouter set (Claude, GPT, Gemini, DeepSeek,
Qwen, Grok, Kimi); any other id from the OpenRouter catalog works the same way,
and unknown ids fall back to a 128k context budget unless you set
`providers.openrouter.contextWindow` or list the model in `providers.openrouter.models`.

## Architecture

See [ARCHITECTURE.md](ARCHITECTURE.md) for detailed architecture documentation.

## Development

```bash
# Run tests
pnpm run test

# Typecheck all packages
pnpm run typecheck

# Format code
pnpm run format

# Build all packages
pnpm run build

# CLI dev mode
pnpm --filter @coded/cli dev

# Desktop dev mode
pnpm --filter @coded/desktop dev
```

## License

MIT License - see [LICENSE](LICENSE) for details.