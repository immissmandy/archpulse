# Hardware support

Native Linux sources supply CPU model, per-core usage/frequency, PSI, memory, swap, DMI, mounted filesystems and hwmon sensors. sysinfo's optional GPU adapter provides vendor/model, usage and memory when the driver exposes them. GPU adapters are retained in thread-local sampling-worker storage to avoid repeated driver initialization; NVML/Vulkan objects are never unsafely marked Send. Unsupported values remain null/unavailable. No guessed temperature limits are assigned.

Linux power_supply supplies available battery fields, using original field names and native units (energy: µWh; power: µW; capacity: %; cycle_count: cycles). This release does not infer a missing battery health percentage, runtime or TDP. Charge threshold writes are not implemented.

x86_64 is the packaged target. Linux interfaces make the source extensible, but ARM builds, multi-GPU behavior, AMD/NVIDIA readings, SMART/NVMe vendor decoding, encrypted drive topology, Handheld identification/TDP and external-drive trash have not been validated. Filesystem capacity is generic statvfs data; Btrfs CoW/reflink savings are not inferred from logical sizes. Btrfs snapshots are not automatically available merely because the filesystem is Btrfs.

Only actual local test hardware is listed in TESTING.md. Missing hardware never authorizes speculative writes.
