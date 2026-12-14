//! # Hello
//!
//! A coroutine greeting the user with a desktop notification, run on an
//! application whose notify module is io-notify-dbus's. README.md shows
//! this file as is.

use io_free::{app, io::Io, run::Run, vocab::Yields};
use io_notify::{NotifyAsk, NotifySend, NotifySendError, NotifySendParams};

/// The protocol: no session bus of its own, only requests.
async fn greet<V: Yields<NotifySend>>(io: Io<V>) -> Result<(), NotifySendError> {
    let params = NotifySendParams {
        summary: String::from("Hello"),
        body: String::from("from a coroutine"),
        sound_name: Some(String::from("message-new-instant")),
    };

    io.notify_send(params).await
}

app! {
    notify: io_notify_dbus;
}

fn main() {
    let mut app = App::new(&());

    match app.run(greet) {
        Ok(()) => println!("notified"),
        Err(NotifySendError::Unavailable) => println!("no notification service"),
        Err(err) => println!("{err}"),
    }
}
