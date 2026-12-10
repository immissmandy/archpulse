# Security

ArchPulse 0.1.0 is an early development release, not independently audited. Do not deploy the privileged helper to systems requiring a production security assurance without reviewing its source and packaging.

The GUI refuses effective UID 0. No sudo password is requested or stored. The only root operation is typed package-cache retention via paccache and per-call Polkit. Browser data, audit logs, security settings, kernel files, bootloaders, encryption metadata, firewall and package databases have no write API.

Report vulnerabilities privately to the repository maintainer through the hosting platform's private security reporting mechanism when a public upstream exists. The upstream repository is https://github.com/immissmandy/archpulse. Do not post exploit details or personal paths in public issues. Never send passwords or full system histories.

Trust assumptions: kernel, system bus, Polkit, /usr/bin tools and root-owned package configuration are trusted. Another process with the same UID can already read or change user data; ArchPulse does not sandbox that security principal. User cleaning does not grant root privileges. Files are revalidated and moved to private quarantine before final unlink. Altered objects are retained and reported. Review residual concurrency limitations in docs/SECURITY_MODEL.md.

Security regressions require fixture tests. No tests may mutate host maintenance state. A failed authorization or missing dependency must fail closed.
