'use strict';
const $ = id => document.getElementById(id);
let mode = 'build';
const transcript = $('transcript');
function message(label, value, assistant = false) {
  const el = document.createElement('div');
  el.className = 'message' + (assistant ? ' assistant' : '');
  const title = document.createElement('small');
  title.textContent = label;
  const p = document.createElement('p');
  p.textContent = value;
  el.append(title, p);
  transcript.append(el);
}
function tool(value) {
  const el = document.createElement('div');
  el.className = 'tool';
  el.textContent = value;
  transcript.append(el);
}
function demo(prompt) {
  transcript.replaceChildren();
  message('YOU', prompt);
  message('CODED / SIMULATED', mode === 'plan'
    ? 'I would inspect the relevant files and outline an implementation plan. No files would be modified.'
    : 'I would inspect the project, prepare a proposed change and request approval before sensitive actions.', true);
  tool('✓ Simulated project inspection');
  tool(mode === 'plan' ? '◇ Read-only plan · no changes' : '◇ Proposed change · awaiting approval');
}
document.querySelectorAll('[data-mode]').forEach(button => button.addEventListener('click', () => {
  mode = button.dataset.mode;
  document.querySelectorAll('[data-mode]').forEach(b => b.setAttribute('aria-pressed', String(b === button)));
  $('modeLabel').textContent = mode === 'build' ? 'Build' : 'Plan';
  demo('Add tests for the authentication module.');
}));
$('model').addEventListener('change', e => { $('provider').textContent = e.target.value; });
$('composer').addEventListener('submit', e => {
  e.preventDefault();
  const prompt = $('prompt').value.trim();
  if (!prompt) return;
  demo(prompt);
  $('prompt').value = '';
});
$('copy').addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText($('clone').textContent);
    $('copyStatus').textContent = 'Clone command copied.';
  } catch {
    $('copyStatus').textContent = 'Clipboard unavailable. Select and copy the command manually.';
  }
});