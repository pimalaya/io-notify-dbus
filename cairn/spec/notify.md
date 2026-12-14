---
cairn: spec
capability: notify
status: current
---

# Notify

The blocking notify module of an application's catalogue, answering io-notify's `NotifySend` through the freedesktop.org Notifications interface of the session bus, over libdbus (built from source with `vendored`). io-notify-zbus answers the same interface over zbus, io-notify-rust the native notification centres of macOS and Windows.

### Requirement: Desktop notifications for coroutines

`NotifyDbus` SHALL be built from nothing and connect to the session bus at its first notification. It SHALL call `Notify` with the notification's summary and body, named after the running program's file name, with no icon nor action, the service's own expiry, and the `sound-name` hint, a string, when `NotifySendParams::sound_name` names a sound (no hint otherwise), waiting 5 s at most for the answer.

#### Scenario: An alarm asking its sound
- GIVEN a notification whose `sound_name` is `alarm-clock-elapsed`
- WHEN `NotifyDbus` builds its `Notify` call
- THEN the hints hold `sound-name` set to `alarm-clock-elapsed`, and a notification naming no sound carries no hint

### Requirement: No notification service

A host whose session bus cannot be reached, or whose bus has no notification service (the bus answering `ServiceUnknown`, `NameHasNoOwner`, `NoReply` or `Spawn.ServiceNotFound`), SHALL answer `NotifySendError::Unavailable`, and SHALL try to connect again at the next notification. Any other failure SHALL be `NotifySendError::Failed`, libdbus's error whole as its source.

#### Scenario: A headless machine
- GIVEN a session bus address leading nowhere
- WHEN a coroutine asks two notifications on a catalogue holding `io_notify_dbus`
- THEN each answers `Unavailable`, and the coroutine goes on

### Requirement: A catalogue module

The crate root SHALL export `Module<'a>`, naming `NotifyDbus`, and `Slot`, naming io-notify's `NotifySlot`, so a catalogue reads `notify: io_notify_dbus;`. The module SHALL serve blocking catalogues (`Serve`). The crate's only cargo feature SHALL be `vendored`, building libdbus from source.
