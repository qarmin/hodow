use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const PORT: u16 = 7878;
const OWN_LIBRARY: &str = "libhodow_android.so";
const EXEC_LIBRARY: &str = "libhodow_exec.so";
const READY_POLL: Duration = Duration::from_millis(250);
const CONNECT_TIMEOUT: Duration = Duration::from_millis(200);

pub fn dashboard_url() -> String {
    format!("http://127.0.0.1:{PORT}/")
}

/// The bundled binary sits next to this library in the app's `nativeLibraryDir`, the only place Android 10+ lets an app execute from.
fn exec_path() -> io::Result<PathBuf> {
    let maps = std::fs::read_to_string("/proc/self/maps")?;
    maps.lines()
        .filter_map(|line| line.split_whitespace().last())
        .find(|path| path.ends_with(OWN_LIBRARY))
        .and_then(|path| PathBuf::from(path).parent().map(|dir| dir.join(EXEC_LIBRARY)))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("{OWN_LIBRARY} not found in /proc/self/maps"),
            )
        })
}

pub struct Server {
    child: Child,
}

impl Server {
    pub fn start(data_dir: &str) -> io::Result<Self> {
        let exe = exec_path()?;
        log::info!("starting {} serve, data in {data_dir}", exe.display());
        let mut command = Command::new(&exe);
        command
            .args(["serve", "--local", "--no-open", "--port", &PORT.to_string()])
            .env(hodow_common::datadir::ENV_VAR, data_dir)
            .stdin(Stdio::null());
        // SAFETY: only prctl, async-signal-safe; the child must not outlive the app, whatever kills it.
        unsafe {
            command.pre_exec(|| {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        Ok(Self {
            child: command.spawn()?,
        })
    }

    pub fn exited(&mut self) -> Option<ExitStatus> {
        self.child.try_wait().ok().flatten()
    }

    pub fn stop(&mut self) {
        if let Err(e) = self.child.kill() {
            log::warn!("stopping hodow serve: {e}");
        }
        let _ = self.child.wait();
    }
}

pub fn wait_until_ready(ready: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, PORT));
        while TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).is_err() {
            std::thread::sleep(READY_POLL);
        }
        log::info!("hodow serve answers on {addr}");
        ready.store(true, Ordering::Release);
    });
}
