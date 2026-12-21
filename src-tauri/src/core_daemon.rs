use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const DEFAULT_CORE_ADDR: &str = "127.0.0.1:3010";

pub struct ManagedCore {
    child: Mutex<Option<Child>>,
}

impl ManagedCore {
    pub fn new() -> Self {
        Self {
            child: Mutex::new(None),
        }
    }

    pub fn is_core_listening() -> bool {
        let Ok(addr) = DEFAULT_CORE_ADDR.parse::<SocketAddr>() else {
            return false;
        };
        TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok()
    }

    fn resolve_core_bin() -> PathBuf {
        if let Ok(explicit) = std::env::var("BRM_CORE_BIN") {
            let p = PathBuf::from(explicit);
            if p.exists() {
                return p;
            }
        }
        // Binario instalado por paquete de Arch (PKGBUILD)
        let sys_bin = PathBuf::from("/usr/bin/brmplayer");
        if sys_bin.exists() {
            return sys_bin;
        }
        // Fallback para desarrollo junto al repo hermano ../brMplayer
        if let Ok(cwd) = std::env::current_dir() {
            for rel in [
                "../brMplayer/target/release/brmplayer",
                "../brMplayer/target/debug/brmplayer",
                "../../brMplayer/target/release/brmplayer",
                "../../brMplayer/target/debug/brmplayer",
            ] {
                let cand = cwd.join(rel);
                if cand.exists() {
                    return cand;
                }
            }
        }
        PathBuf::from("brmplayer")
    }

    pub fn ensure_started(&self) {
        if Self::is_core_listening() {
            return;
        }
        let bin = Self::resolve_core_bin();
        let spawned = Command::new(&bin)
            .args(["--mode", "local"])
            .env("BRM_MODE", "local")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();

        if let Ok(child) = spawned {
            *self.child.lock().unwrap() = Some(child);
            let deadline = Instant::now() + Duration::from_secs(6);
            while Instant::now() < deadline {
                if Self::is_core_listening() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(120));
            }
        }
    }

    pub fn stop_if_owned(&self) {
        if let Some(mut child) = self.child.lock().unwrap().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for ManagedCore {
    fn drop(&mut self) {
        self.stop_if_owned();
    }
}
