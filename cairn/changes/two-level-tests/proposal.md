---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations, the OS included. A failure policy of a host (reopen, retry, silence) is a pure decision a unit test covers. This proposal is the inventory; it changes no code.

io-notify-dbus is a host over libdbus. Its one unit test (`notify_hints`) and its one integration test (the real libdbus facing a session bus address that leads nowhere) are fine as they are. What is missing: the host's silence policy (which bus errors read as `Unavailable`) has no pure decision and no test, and nothing runs against a real bus.

## Summary

Pure unit tests in src/: 1 (src/lib.rs a_sound_name_is_the_sound_name_hint).

Classified: 2 tests, both in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 1 | readme.rs 1 |
| H, F, C, O, G | 0 | |
| P, policy | 0 existing rows; 1 decision to extract (see below) | |
| I, integration (libdbus, no bus) | 1 | notify.rs 1 |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 1, notify 1, readme 1. After: lib 3 (the hint, the policy, the README), notify 1 plus the gaps filled, readme gone.

## Tables

### tests/notify.rs (the OS)

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| without_a_session_bus_dbus_answers_unavailable | I | The test binary re-run in a child whose `DBUS_SESSION_BUS_ADDRESS` leads nowhere: real libdbus fails to connect, twice, through the crate's module in `app!`. | keep |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; question Q1 |

## Policies with no test

| Policy | Where | Target |
| --- | --- | --- |
| Silence: a bus error named `ServiceUnknown`, `NameHasNoOwner`, `NoReply` or `Spawn.ServiceNotFound` is `Unavailable`, any other `Failed` | src/lib.rs `NOTIFY_UNAVAILABLE` (lines 24-29) and the inline guard of `send` (lines 81-88) | extract `fn notify_unavailable(name: Option<&str>) -> bool`, behaviour unchanged, unit tested over the four names, another name and `None` |

## Test-only code

Production code: none. The one `#[cfg(test)]` site (src/lib.rs line 172) opens the test module closing the file.

Fakes in tests/: none. `in_child` (lines 24-47) re-runs the test binary in a child process; it is the OS, not a peer. Style, to fix while there: the test imports inside its body and writes `io_free::io::Io<AppVocab>` inline (line 64), which the family's rules write as a `use` at the top.

## Integration gaps

| Behaviour | Real thing | Note |
| --- | --- | --- |
| A bus with no notification service answers `Unavailable` (the `ServiceUnknown` path) | a private `dbus-daemon --session --print-address` started by the test, from the devshell and on the runner (`dbus` package) | the child-process trick of the existing test, pointed at the private bus: the machine's own session bus is never reached, as AGENTS.md asks |
| A notification reaches a real service with its summary, body and `sound-name` hint | the private bus plus a real notification server on it (dunst under Xvfb, say) | question Q2: which server, and whether CI carries it |
| A bus unreachable at the first notification and reachable at the next is connected then | the private `dbus-daemon`, started between the two | pins "tries again at the next" of the spec |

## Questions for the owner

- Q1 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
- Q2: the delivered path needs a real notification server on a private bus; is a headless dunst (Xvfb) on the CI runner acceptable, or is the private bus with no service (the `Unavailable` path) enough?
- Q3 (behaviour, not a test): `NotifyDbus` keeps its connection once made. If the bus goes away later (a session restart), every send fails with libdbus's disconnection error as `Failed`, never reconnecting; the spec only asks a retry when the bus could not be reached. Drop the connection on a disconnection error? That would be its own change, its decision unit tested beside `notify_unavailable`.
