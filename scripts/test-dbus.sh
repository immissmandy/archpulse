#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p archpulse-daemon
# A private bus only; no host Polkit service or maintenance is invoked.
dbus-run-session -- bash -euo pipefail -c '
export DBUS_SYSTEM_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS"
./target/debug/archpulse-daemon > /tmp/archpulse-dbus-fixture.log 2>&1 &
daemon_pid=$!
authority_pid=""
trap '\''kill "$daemon_pid" ${authority_pid:-} 2>/dev/null || true'\'' EXIT
for attempt in {1..50}; do
 if gdbus call --system --dest org.archpulse.Maintenance1 --object-path /org/archpulse/Maintenance1 --method org.archpulse.Maintenance1.Version > /tmp/archpulse-dbus-version.txt 2>/dev/null; then break; fi
 sleep .1
done
[[ "$(cat /tmp/archpulse-dbus-version.txt)" == *"0.1.0"* ]]
if gdbus call --system --dest org.archpulse.Maintenance1 --object-path /org/archpulse/Maintenance1 --method org.archpulse.Maintenance1.TrimPackageCache 0 > /tmp/archpulse-dbus-invalid.txt 2>&1; then exit 1; fi
grep -q InvalidArgs /tmp/archpulse-dbus-invalid.txt
if gdbus call --system --dest org.archpulse.Maintenance1 --object-path /org/archpulse/Maintenance1 --method org.archpulse.Maintenance1.TrimPackageCache 3 > /tmp/archpulse-dbus-denied.txt 2>&1; then exit 1; fi
# No authority is installed on the fixture bus. Authorization must fail closed.
grep -Eq "ServiceUnknown|not provided|not found|Failed" /tmp/archpulse-dbus-denied.txt
mkdir -p artifacts
python tests/fixtures/deny-polkit.py artifacts/polkit-denial.json > /tmp/archpulse-policy-fixture.log 2>&1 &
authority_pid=$!
for attempt in {1..50}; do
 if gdbus introspect --system --dest org.freedesktop.PolicyKit1 --object-path /org/freedesktop/PolicyKit1/Authority >/dev/null 2>&1; then break; fi
 sleep .1
done
if gdbus call --system --dest org.archpulse.Maintenance1 --object-path /org/archpulse/Maintenance1 --method org.archpulse.Maintenance1.TrimPackageCache 3 > /tmp/archpulse-dbus-polkit-denied.txt 2>&1; then exit 1; fi
grep -q AccessDenied /tmp/archpulse-dbus-polkit-denied.txt
grep -q '\''"denied": true'\'' artifacts/polkit-denial.json

'
echo 'Private D-Bus IPC: version, invalid parameter and unavailable authority and real typed Polkit denial PASS'
