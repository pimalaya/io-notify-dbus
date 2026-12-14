//! # Notify
//!
//! The notify module against real libdbus: with no session bus, and with
//! a private `dbus-daemon` of the test's own, holding no notification
//! service or one whose activation fails. Each case runs again in a child
//! process whose session bus address leads nowhere or to the private bus,
//! so no desktop of the machine running it is ever notified.

use std::{
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{self, Child, Command, Stdio},
    time::{Duration, Instant},
};

use dbus::Error as BusError;
use io_free::{app, io::Io, run::Run};
use io_notify::{NotifyAsk, NotifySendError, NotifySendParams};

app! {
    notify: io_notify_dbus;
}

/// A notification asking the alarm sound, so its hint is built too.
fn mail() -> NotifySendParams {
    NotifySendParams {
        summary: String::from("Mail"),
        body: String::from("2 new"),
        sound_name: Some(String::from("message-new-email")),
    }
}

/// Sends [`mail`] through the module of a catalogue.
fn notify(app: &mut App<'_>) -> Result<(), NotifySendError> {
    app.run(|io: Io<AppVocab>| io.notify_send(mail()))
}

/// Set in the child process a test runs in.
const NOTIFY_CHILD: &str = "IO_NOTIFY_DBUS_NOTIFY_CHILD";

/// The directory of a test's private bus, handed to its child.
const NOTIFY_BUS_DIR: &str = "IO_NOTIFY_DBUS_BUS_DIR";

/// Whether this process is the child of `test`; else runs `test` in a child
/// whose session bus is `address` and asserts it passed.
fn in_child(test: &str, address: &str, dir: Option<&Path>) -> bool {
    if env::var_os(NOTIFY_CHILD).is_some() {
        return true;
    }

    let mut child = Command::new(env::current_exe().unwrap());
    child
        .args([test, "--exact", "--test-threads=1"])
        .env(NOTIFY_CHILD, "1")
        .env("DBUS_SESSION_BUS_ADDRESS", address);

    if let Some(dir) = dir {
        child.env(NOTIFY_BUS_DIR, dir);
    }

    let output = child.output().unwrap();
    let shown = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "{test} failed in its child:\n{shown}"
    );

    false
}

/// A private bus directory: its configuration, its socket and, when asked,
/// a notification service whose activation runs `false`.
struct BusDir {
    path: PathBuf,
}

impl BusDir {
    fn new(tag: &str, failing_service: bool) -> Self {
        let path = env::temp_dir().join(format!("io-notify-dbus-{}-{tag}", process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();

        let services = path.join("services");
        let mut servicedir = String::new();

        if failing_service {
            fs::create_dir_all(&services).unwrap();
            let service = format!(
                "[D-BUS Service]\nName=org.freedesktop.Notifications\nExec={}\n",
                program("false").display(),
            );
            fs::write(services.join("notifications.service"), service).unwrap();
            servicedir = format!("<servicedir>{}</servicedir>", services.display());
        }

        let config = format!(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\"
 \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">
<busconfig>
  <type>session</type>
  <listen>unix:path={}</listen>
  <auth>EXTERNAL</auth>
  {servicedir}
  <policy context=\"default\">
    <allow send_destination=\"*\"/>
    <allow own=\"*\"/>
    <allow receive_sender=\"*\"/>
  </policy>
</busconfig>
",
            path.join("bus").display(),
        );
        fs::write(path.join("bus.conf"), config).unwrap();

        Self { path }
    }

    fn address(&self) -> String {
        format!("unix:path={}", self.path.join("bus").display())
    }
}

impl Drop for BusDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// A `dbus-daemon` listening on the socket of a [`BusDir`], killed when
/// dropped.
struct Bus {
    daemon: Child,
}

impl Bus {
    /// Starts the daemon of `dir` and waits until it listens.
    fn start(dir: &Path) -> Self {
        let config = dir.join("bus.conf");
        let mut daemon = Command::new(program("dbus-daemon"))
            .arg(format!("--config-file={}", config.display()))
            .args(["--nofork", "--print-address=1"])
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();

        let mut address = String::new();
        let stdout = daemon.stdout.take().unwrap();
        BufReader::new(stdout).read_line(&mut address).unwrap();

        if !address.starts_with("unix:") {
            let mut stderr = String::new();
            let _ = daemon.stderr.take().unwrap().read_to_string(&mut stderr);
            panic!("dbus-daemon did not start: {stderr}");
        }

        Self { daemon }
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}

/// The path of `name` in `PATH`.
fn program(name: &str) -> PathBuf {
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|program| program.is_file())
        .unwrap_or_else(|| panic!("{name} not found in PATH"))
}

#[test]
fn without_a_session_bus_dbus_answers_unavailable() {
    let address = "unix:path=/nonexistent/io-notify-dbus";

    if !in_child(
        "without_a_session_bus_dbus_answers_unavailable",
        address,
        None,
    ) {
        return;
    }

    let mut app = App::new(&());
    let first = notify(&mut app);
    let again = notify(&mut app);

    assert!(
        matches!(first, Err(NotifySendError::Unavailable)),
        "{first:?}"
    );
    assert!(
        matches!(again, Err(NotifySendError::Unavailable)),
        "{again:?}"
    );
}

/// A real bus answering `ServiceUnknown`: no notification service. The
/// answer comes at once, where a bus not answering (`NoReply`, also read as
/// `Unavailable`) would take the host's five seconds.
#[test]
fn a_bus_without_a_notification_service_answers_unavailable() {
    let test = "a_bus_without_a_notification_service_answers_unavailable";

    if env::var_os(NOTIFY_CHILD).is_none() {
        let dir = BusDir::new("none", false);
        let _bus = Bus::start(&dir.path);
        in_child(test, &dir.address(), None);
        return;
    }

    let mut app = App::new(&());
    let start = Instant::now();
    let first = notify(&mut app);
    let again = notify(&mut app);

    assert!(
        start.elapsed() < Duration::from_secs(4),
        "{:?}",
        start.elapsed()
    );
    assert!(
        matches!(first, Err(NotifySendError::Unavailable)),
        "{first:?}"
    );
    assert!(
        matches!(again, Err(NotifySendError::Unavailable)),
        "{again:?}"
    );
}

/// No bus at the first notification, one started before the second: the
/// host connects then, and the bus's failure to start the notification
/// service is a failure, libdbus's error whole as its source.
#[test]
fn a_bus_reached_at_the_second_notification_is_connected_then() {
    let test = "a_bus_reached_at_the_second_notification_is_connected_then";

    if env::var_os(NOTIFY_CHILD).is_none() {
        let dir = BusDir::new("late", true);
        in_child(test, &dir.address(), Some(&dir.path));
        return;
    }

    let dir = PathBuf::from(env::var_os(NOTIFY_BUS_DIR).unwrap());
    let mut app = App::new(&());

    let first = notify(&mut app);
    assert!(
        matches!(first, Err(NotifySendError::Unavailable)),
        "{first:?}"
    );

    let _bus = Bus::start(&dir);
    let second = notify(&mut app);

    let Err(err @ NotifySendError::Failed(_)) = second else {
        panic!("{second:?}");
    };

    let source = err.source().unwrap();
    let source = source.downcast_ref::<BusError>().unwrap();
    assert_eq!(
        source.name(),
        Some("org.freedesktop.DBus.Error.Spawn.ChildExited"),
    );
}
