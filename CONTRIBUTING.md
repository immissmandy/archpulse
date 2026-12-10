# Contributing

Use Rust stable >=1.95 and the locked Node dependencies. Run `bash scripts/check.sh` before submission. Keep production adapters separate from fixtures. Never add mock measurements or unconditional success paths to production commands.

A new mutation requires a typed operation, backend input validation, defined capability prerequisites, an exact preview, appropriate authorization, conflict checks, logging, documented reversibility and security regression tests. Privileged arbitrary paths or commands are not acceptable. Unknown hardware support must remain unavailable until verified. A feature shown in navigation is not proof of implementation; update FEATURE_MATRIX.md honestly.

Use i18next keys for application prose. External system output remains source data. Keep lists and monitoring histories bounded. Do not remove failing assertions to make a check green. Test destructive behavior only with owned temporary fixtures. Do not enable maintenance on developer machines.
