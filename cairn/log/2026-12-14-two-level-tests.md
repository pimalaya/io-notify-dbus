---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels

GUIDELINES tests-002 and the family rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) carried out, but for the rows waiting on the owner (Q1 readme, Q2 a real notification server, Q3 reconnecting after a disconnection): the change stays active.

- The silence policy became a pure decision, `notify_unavailable` in src/lib.rs, which `send` calls; behaviour unchanged. Two unit tests pin it: the four bus errors read as `Unavailable`, any other name or none as a failure.
- tests/notify.rs runs against a private `dbus-daemon` the test starts from a configuration of its own (no standard service directory, so nothing of the machine is activated), its child process pointed at it: a bus with no notification service answers `Unavailable` at once, and a bus started between two notifications is connected at the second, where a notification service whose activation runs `false` fails with libdbus's `Spawn.ChildExited` as the source of `Failed`. The machine's own session bus is still never reached.
- The catalogue and `Io` of tests/notify.rs and the `app!` of the src/lib.rs doc example are imported rather than written inline.
- The CI jobs install the `dbus` package for `dbus-daemon`.

Counts per binary, default and all features alike: lib 1 to 3, notify 1 to 3, readme 1 to 1. No test was removed.
