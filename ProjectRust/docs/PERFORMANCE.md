# Performance evidence

## Long-history context preparation

The Rust core before and after the ownership change was measured in fresh
processes, three samples per state, using /usr/bin/time -l. Both binaries use the
same workspace test profile (opt-level=1, debug=0). The isolated workload builds
60 user messages of 512 KiB each, constructs one Agent, and prepares context
with window 128000. The source-compatible last two oversized messages remain.

| Measurement | Before | After |
| --- | ---: | ---: |
| Median maximum resident set size, native tool units | 101531648 | 39452672 |
| Samples | 3 | 3 |

The measured median peak RSS reduction is 61.14% for this
workload. Agent initialization now moves history into its active owner, and
context preparation borrows unchanged messages until selecting the retained
suffix. Old write/edit fields are replaced before their large strings are cloned.
All 200 original preparation cases and 120 retention cases are tracked separately
from this measurement. Source defects for zero-count retention and leading orphan
results are documented in the migration analysis.

Raw runs, binary hashes, source hashes and method are in
[evidence/context-memory-comparison.json](evidence/context-memory-comparison.json).
The workload is an explicitly run ignored test; use scripts/measure_context_memory.py
with a preserved matching test binary and a new --prefix basename for a new study.
The existing measurement names are protected from overwrite.

## Remaining measurements

Original-versus-Rust application startup, steady memory/CPU, streaming latency,
long-chat UI rendering, release package size comparisons and other targets remain
NOT_MEASURED at the complete-application level. The isolated result above does
not close those requirements.
