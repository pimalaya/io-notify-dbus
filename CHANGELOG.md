# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the blocking libdbus host of the io-notify request, carved out of io-free-hosts' `notify::dbus` module: `NotifyDbus`, serving `NotifySend` through the freedesktop.org Notifications interface of the session bus, sending `NotifySendParams::sound_name` as the `sound-name` hint, and answering `NotifySendError::Unavailable` when no notification service answers.

  Paths `io_free_hosts::notify::dbus` become `io_notify_dbus`: the crate root exports `Module<'a>` and `Slot` (`io_notify::NotifySlot`), so a catalogue reads `notify: io_notify_dbus;`. The `notify-dbus` feature of io-free-hosts is the crate itself; its `vendored` feature builds libdbus from source.
