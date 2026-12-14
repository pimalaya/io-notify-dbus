---
cairn: log
change: bootstrap
landed: 2026-12-14
---

# Bootstrap

Carved out of io-free-hosts' `notify::dbus` module (io-free-hosts 94a82b2, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`, a host that is a backend rather than a runtime named after it. This is the notify domain's host over libdbus, answering io-notify; io-free's change the-rest-of-the-family-follows (2026-12-14) builds it.

The host, its call and its failures came over unchanged in behaviour. What changed is the shape around them:

- paths: `io_free_hosts::notify::dbus` became the crate root, `io_notify_dbus`, exporting `Module<'a>` and `Slot`; the request is io-notify's (`io_notify::*` for `io_free::notify::*`);
- `Slot` names io-notify's `NotifySlot`, where it named `io_free::slot::Notify`;
- `NotifyDbus` keeps its name;
- features: the `notify-dbus` feature of io-free-hosts is the crate itself; `vendored` stays, forwarding to dbus's alone.

io-free-hosts' dbus cases came over: the unit test of the `sound-name` hint, and the dbus case of tests/notify.rs (its child process now pointed at /nonexistent/io-notify-dbus).

Capabilities recorded: notify.
