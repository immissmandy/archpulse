# Cleaning rules

## Thumbnail PNG cache

Only `$XDG_CACHE_HOME/thumbnails/normal` (fallback `~/.cache/thumbnails/normal`). Basename must be 32 hexadecimal characters plus `.png`, regular file, current effective UID, one link, same device, mtime at least seven days old. No recursive scan, sockets, locks, active databases, source trees, profiles or documents. At most 100,000 directory entries are inspected; beyond that planning fails. Missing or unsafe cache directories are reported.

The exact plan records name, logical/allocated size, UID, device/inode, mtime/ctime and nanoseconds. It expires after five minutes. No preselection. Dry Run validates but does not rename/delete. Explicit deletion requires frontend confirmation and backend plan validation. Quarantine uses mode 0700 and fixed basename `item`; changed replacement objects stay there and are reported. This release offers no automatic quarantine recovery button; inspect retained files manually.

Deletion cannot be undone. Thumbnails can be regenerated; this does not restore deleted originals because originals are never targeted. Estimated bytes use st_blocks*512 and exclude hardlinked files. Measured filesystem available-space delta is reported separately and may include other application activity. Compression/CoW can make estimates differ from physical savings; no exact freed-byte guarantee is made.

## Package cache

Administrative, review-required, irreversible, never in automatic user cleanup. Explicit Polkit authorization, keep 3–20 versions, use pacman-contrib's supported paccache mechanism (supervised by coreutils timeout) and configured Pacman CacheDir. No database or installed package removal. Host development tests never execute this mutation.

## Not implemented

Browser histories/cookies/site databases, AUR build trees, shader/developer/container caches, game prefixes, trash, system tmpfiles and journal vacuum are not cleaning rules in 0.1.0. Their absence is a release limitation, not permission to delete directories based on names.
