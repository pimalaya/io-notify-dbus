#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-notify-dbus
//!
//! The blocking libdbus host of the [io-notify] request:
//! [`NotifyDbus`], the notify module of an [io-free] application's
//! catalogue, answering [`NotifySend`] through the freedesktop.org
//! Notifications interface of the session bus, over libdbus (the
//! `vendored` feature builds it from source).
//!
//! The crate root is the module an application names in its catalogue: it
//! exports [`Module`] and [`Slot`], so a line reads
//!
//! ```rust,ignore
//! use io_free::app;
//!
//! app! {
//!     notify: io_notify_dbus;
//! }
//! ```
//!
//! ## No notification service
//!
//! A session bus that cannot be reached, or one where no notification
//! service answers, is answered [`NotifySendError::Unavailable`], and the
//! coroutine goes on. The host connects at the first notification, and
//! tries again at the next when the bus could not be reached.
//!
//! ## Other hosts
//!
//! io-notify-zbus serves the same interface over zbus, blocking and
//! asynchronous; io-notify-rust the native notification centres of macOS
//! and Windows.
//!
//! [io-free]: https://docs.rs/io-free
//! [io-notify]: https://docs.rs/io-notify

use std::{env, time::Duration};

use dbus::{
    Error,
    arg::{PropMap, Variant},
    blocking::Connection,
};
use io_free::{
    app::{self, Serve},
    buffer::HostBuffers,
    pump::Answer,
    vocab::Yields,
};
use io_notify::{NotifySend, NotifySendError, NotifySendParams, NotifySlot};
use log::{debug, trace};

/// How long the notification service may take to answer.
const NOTIFY_TIMEOUT: Duration = Duration::from_secs(5);

/// The errors of a session bus where no notification service answers.
const NOTIFY_UNAVAILABLE: [&str; 4] = [
    "org.freedesktop.DBus.Error.ServiceUnknown",
    "org.freedesktop.DBus.Error.NameHasNoOwner",
    "org.freedesktop.DBus.Error.NoReply",
    "org.freedesktop.DBus.Error.Spawn.ServiceNotFound",
];

/// Shows notifications through the session bus, connected at the first.
///
/// A session bus that cannot be reached is tried again at the next.
#[derive(Default)]
pub struct NotifyDbus {
    connection: Option<Connection>,
}

impl NotifyDbus {
    /// Shows a notification of `summary` over `body`, named after the
    /// running program, asking the sound it names (the `sound-name` hint).
    pub fn send(&mut self, params: NotifySendParams) -> Result<(), NotifySendError> {
        debug!("send desktop notification");
        trace!("summary: {}", params.summary);

        let connection = match &mut self.connection {
            Some(connection) => connection,
            connection => match Connection::new_session() {
                Ok(new) => connection.insert(new),
                Err(err) => {
                    debug!("no session bus: {err}");
                    return Err(NotifySendError::Unavailable);
                }
            },
        };

        let proxy = connection.with_proxy(
            "org.freedesktop.Notifications",
            "/org/freedesktop/Notifications",
            NOTIFY_TIMEOUT,
        );

        let args = (
            app_name(),
            0u32,
            "",
            params.summary.as_str(),
            params.body.as_str(),
            Vec::<&str>::new(),
            notify_hints(&params),
            -1i32,
        );

        let sent: Result<(u32,), Error> =
            proxy.method_call("org.freedesktop.Notifications", "Notify", args);

        match sent {
            Ok(_) => Ok(()),
            Err(err) if notify_unavailable(err.name()) => {
                debug!("no notification service: {err}");
                Err(NotifySendError::Unavailable)
            }
            Err(err) => Err(NotifySendError::failed(err)),
        }
    }
}

/// Built from nothing, connected at the first notification.
impl app::Module<'_> for NotifyDbus {
    type Vocab = NotifySend;
    type View = ();

    fn new((): ()) -> Self {
        Self::default()
    }
}

/// Serves [`NotifySend`] with [`NotifyDbus::send`].
impl<V: Yields<NotifySend>> Serve<NotifySend, V> for NotifyDbus {
    fn serve<B: HostBuffers>(&mut self, ask: NotifySendParams, answer: Answer<'_, V, B>) {
        answer.reply(V::reply(self.send(ask)));
    }
}

/// The module `app!` reads.
pub type Module<'a> = NotifyDbus;

/// Its slot.
pub type Slot = NotifySlot;

/// The file name of the running program, the application's name to the
/// notification service.
fn app_name() -> String {
    let exe = env::current_exe().ok();
    let name = exe.as_deref().and_then(|exe| exe.file_stem());
    name.map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Whether a bus error named `name` means no notification service
/// answers, rather than a failure of the service.
fn notify_unavailable(name: Option<&str>) -> bool {
    name.is_some_and(|name| NOTIFY_UNAVAILABLE.contains(&name))
}

/// The hints of `Notify` for `params`: `sound-name` when it names a sound.
fn notify_hints(params: &NotifySendParams) -> PropMap {
    let mut hints = PropMap::new();

    if let Some(sound) = &params.sound_name {
        hints.insert(String::from("sound-name"), Variant(Box::new(sound.clone())));
    }

    hints
}

#[cfg(test)]
mod tests {
    use dbus::arg::RefArg;
    use io_notify::NotifySendParams;

    use crate::{notify_hints, notify_unavailable};

    #[test]
    fn a_sound_name_is_the_sound_name_hint() {
        let mut params = NotifySendParams {
            summary: String::from("Alarm"),
            body: String::from("Standup"),
            sound_name: None,
        };

        assert!(notify_hints(&params).is_empty());

        params.sound_name = Some(String::from("alarm-clock-elapsed"));
        let hints = notify_hints(&params);

        assert_eq!(hints.len(), 1);
        assert_eq!(hints["sound-name"].0.as_str(), Some("alarm-clock-elapsed"));
    }

    #[test]
    fn a_bus_without_a_notification_service_reads_as_unavailable() {
        let names = [
            "org.freedesktop.DBus.Error.ServiceUnknown",
            "org.freedesktop.DBus.Error.NameHasNoOwner",
            "org.freedesktop.DBus.Error.NoReply",
            "org.freedesktop.DBus.Error.Spawn.ServiceNotFound",
        ];

        for name in names {
            assert!(notify_unavailable(Some(name)), "{name}");
        }
    }

    #[test]
    fn any_other_bus_error_reads_as_a_failure() {
        assert!(!notify_unavailable(Some(
            "org.freedesktop.DBus.Error.AccessDenied"
        )));
        assert!(!notify_unavailable(Some(
            "org.freedesktop.DBus.Error.Spawn.ChildExited"
        )));
        assert!(!notify_unavailable(None));
    }
}
