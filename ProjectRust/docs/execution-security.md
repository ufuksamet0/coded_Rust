# Shell execution threat model

Status: source review of baseline `0c1c66f`; proposed controls below are not
claims about current runtime enforcement. Applies to model-requested
`run_command` across CLI, TUI and desktop. OS-user permissions still apply.

The Stage 01 change now requires an interactive one-shot approval for every
model-requested raw shell command across all frontends. Mode denial and project
denial still win; project allow lists, session approval, `--yes`, and global
automatic approval do not grant raw shell. The request must have a bounded,
single-line command and a valid workspace-relative starting-directory
preview before it can be approved. A session-wide choice in existing clients
is treated as an allow-once for raw shell. Tool results include a
`permissionAudit` object with decision, scope and risk, without duplicating
command contents or output. Existing conversation storage is unchanged and is
not a security log or secret sanitizer. These controls **do not** sandbox the
shell or prove atomic filesystem containment.

## What must be protected

- The selected workspace and unrelated files, especially credentials and user
  configuration.
- Provider tokens and other process secrets, private output and saved sessions.
- User control over side effects: writes, network access, deployments and other
  external actions must stay within the granted scope.
- Host availability, including resources and descendant processes, and the
  integrity of approval and outcome records.

## Trust boundaries and current behavior

1. **Model → tool request.** Model output, repository content and tool output
   are untrusted. `coded-core/src/agent.rs` checks the tool and parse status,
   consults `permissions.rs`, obtains a confirmation when needed, and then
   calls the registry with the request and workspace. Approval here is not OS
   containment.
2. **Settings → policy.** `config.rs` loads workspace configuration as a layer
   and `modes.rs` accepts configured modes. Project settings are not proof of
   owner consent. `permissions.rs` first checks explicit deny and tool
   availability, then allow or auto-allow rules, then mode category policy.
   For an Ask policy, session approval or configured approval shortcuts can
   allow execution. Session approval is keyed to tool name, not one immutable
   command or permission scope.
3. **Approval UI → execution.** `tools.rs` previews command text, resolves
   nondefault working directory and may show heuristic warnings. Warning absence
   does not imply safety. The registry checks the starting directory using
   `paths.rs` before execution. The directory check does not govern what files
   a child opens later. Canonicalization checks are not atomic file-access
   controls.
4. **Application → host process.** `shell.rs` invokes a platform shell, selected
   using the parent environment or a default, with the request interpreted as
   shell text. The child inherits the parent environment except overridden
   values. There is no OS workspace or network sandbox in this execution path.
   Plan-mode file and network policy is not a child-process enforcement boundary.
5. **Host process → application and provider.** Output and errors are captured
   and bounded; command text and resulting output are returned to the agent.
   Size limits do not provide secret scrubbing. A timeout or cancellation
   requests process-tree termination (Unix process group; Windows cleanup
   helper plus direct child kill); this is best effort, not a resource sandbox
   or a guarantee that all descendants stop. A started process may already
   have produced side effects before cancellation.

## Risks and defensive requirements

| Risk | Required control |
| --- | --- |
| Shell interpretation changes intended scope | Use structured executable and arguments for supported commands and disable raw shell by default where unattended or read-only behavior is expected. If raw shell is explicitly supported, require a distinct, clear approval stating that host effects are not inferred from text. Heuristics remain advisory. |
| Untrusted executable, search path or startup configuration | Select a trusted executable using platform-specific rules, constrain lookup and the execution environment, and avoid unneeded startup configuration. Apply equivalent trust controls to helpers used for process cleanup. |
| Effective permission broader than the approval | Bind the decision to an immutable execution request: executable/arguments or raw shell text, resolved workspace, execution class, capability scope and expiry. No broad reusable shell grant by tool name. Require trusted user consent before a workspace config can widen policy. Missing, ambiguous or stale approvals fail closed. |
| Workspace, network or credentials exposed to the child | Enforce intended workspace and network boundaries in the execution backend, not via prompt or working directory. Use a minimal child environment, isolate credentials and redact secrets before output is used in a provider request or persisted. Treat command text as sensitive as well as output. |
| Denied operation retried or approved after cancellation | Validate the prepared request again at execution; discard stale, cancelled or rejected requests. Distinguish denied, spawn failure, timeout, cancellation and normal exits. Record cleanup failures and do not imply that cancellation rolled back side effects. |
| Unbounded effects or misleading evidence | Set platform-appropriate resource, output and time limits, manage descendants using appropriate OS primitives, and log only necessary decision metadata with bounded retention and redaction. Never use output alone to infer that a policy was enforced. |

## Completion and verification

- **Threat-model task:** reviewed document names assets, trust boundaries,
  platform assumptions, current controls and remaining gaps. Link the accepted
  revision from the release PR.
- **Shell hardening task:** verify deny-by-default for unknown or unapproved
  requests; one-shot grants remain scoped, denial or cancellation does not
  start a process, and policy does not loosen from untrusted settings.
  Use synthetic, non-destructive fixtures and test each supported frontend
  through the shared core behavior.
- **Filesystem isolation task:** verify intended access boundaries as effective
  OS behavior across supported platforms, not merely as a lexical or
  canonical path precheck. Keep project filesystem tools and the launched
  process threat surfaces separate in the evidence.
- **Operational and confidentiality gates:** demonstrate bounded execution,
  timeout and cancellation outcomes, cleanup reporting, and output/metadata
  that never disclose synthetic test secrets. Keep live sandbox, egress and
  cross-platform isolation claims open until specifically verified.
