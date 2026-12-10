# Performance and memory

The Performance Center reads CPU cpufreq driver/governor/available governors and current swappiness from native interfaces. `powerprofilesctl list` inspects supported power-profiles-daemon profiles. No profile writes, sysctl writes, boost switches, frequency caps, priorities, voltage, fan or TDP writes are implemented.

Balanced/Gaming/Productivity/Battery Saver/Silent/Custom are part of the future full-product specification, not implemented selectable profiles. Existing TLP/tuned/auto-cpufreq configurations are not overwritten. Gaming tools are detected and GameMode status can be queried; game launch, nested sessions and automatic restoration are absent.

RAM uses MemAvailable, not MemFree, for available memory. PSI and /proc/swaps are shown as source data. RSS can include shared memory; Memory Boost offers reviewed same-user process closing through pidfd with before/after MemAvailable readings. No process is selected or closed automatically. SIGTERM is the default; expert SIGKILL requires an additional confirmation. An observed available-memory delta includes unrelated system activity. PSS and leak diagnosis are not implemented. No drop_caches, swapoff or ZRAM reset exists. This avoids artificial RAM-score improvements.

Targets: bounded 60-point frontend histories, configurable >=1-second sampling, reduced hidden-window frequency, bounded read-only scans, no idle background maintenance by default. Start time <3s and low idle CPU are targets, not claims. Measurements belong in TESTING.md with build mode, machine and interval.
