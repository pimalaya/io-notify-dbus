---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner rulings on Q1 (readme, family-wide), Q2 (a real notification server in CI) and Q3 (reconnect after a disconnection): open.
- [x] Extract `notify_unavailable(name: Option<&str>) -> bool` from `send`, behaviour unchanged, and unit test it in the test module closing src/lib.rs (a_bus_without_a_notification_service_reads_as_unavailable, any_other_bus_error_reads_as_a_failure).
- [ ] Move readme_shows_the_hello_example as ruled in Q1; delete tests/readme.rs. Left as is until Q1 is ruled.
- [x] Keep without_a_session_bus_dbus_answers_unavailable; move its imports to the top of tests/notify.rs (the catalogue too, `app!` imported, `Io` no longer inline-qualified; the src/lib.rs doc example imports `app` as well).
- [x] Integration: a private `dbus-daemon` with no notification service answers `Unavailable` (a_bus_without_a_notification_service_answers_unavailable, at once, so not through `NoReply`); a bus started between two notifications is connected at the second (a_bus_reached_at_the_second_notification_is_connected_then: the private bus activates a notification service running `false`, so the second notification fails with libdbus's `Spawn.ChildExited` whole as its source). The CI jobs install the `dbus` package for `dbus-daemon`; the devshell's `dbus` already carries it.
- [ ] Integration: a notification delivered to a real server on the private bus, if ruled in Q2.
- [x] Gate, both CI legs (system libdbus and `--all-features` vendored): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (both legs), `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 1, notify 1, readme 1) and after (lib 3, notify 3, readme 1).
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q1 to Q3 are ruled and carried out.
