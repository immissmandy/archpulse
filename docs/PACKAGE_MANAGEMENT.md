# Package management

All GUI package operations in 0.1.0 are read-only: `pacman -Qi`, `-Qm`, `-Qdt`, `-Q`, `-Dk`; Flatpak listing. Foreign packages are not necessarily AUR packages. Orphan status describes install reason and dependency relations, not usefulness.

Update checks use checkupdates with its separate database. A user starts the check explicitly; it can contact configured repositories. Exit 2 means no available updates. This release provides no installation/removal/system-upgrade/AUR-build transaction. It never uses `pacman -Sy`, disables signatures, imports keys, deletes locks or confirms conflicts automatically. Kernel listing currently shows package inventory rather than an audited bootability model, so kernel changes are blocked.

The only write adapter is paccache retention in the privileged service, documented separately. It keeps at least three locally cached versions; it does not promise that three versions actually exist or guarantee downgrade compatibility. Manjaro-specific update workflows and interactive upgrade transactions remain unimplemented.
