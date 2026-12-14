use std::env;
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process;
use std::thread;
use std::time::Duration;

const TARGETS: &[([u8; 4], u16)] = &[
    ([1, 1, 1, 1], 443), // Cloudflare
    ([8, 8, 8, 8], 443), // Google
];
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const POLL_INTERVAL: Duration = Duration::from_secs(10);

#[derive(PartialEq, Clone, Copy)]
enum NetState {
    Unknown,
    Online,
    Offline,
}

fn has_internet() -> bool {
    TARGETS.iter().any(|&(ip, port)| {
        let addr = SocketAddr::from((ip, port));
        TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).is_ok()
    })
}

fn write_sysfs(led_dir: &Path, file: &str, value: &str) {
    if let Err(e) = fs::write(led_dir.join(file), value) {
        eprintln!(
            "failed to write '{}' to {:?}: {}",
            value,
            led_dir.join(file),
            e
        );
    }
}

fn set_led_online(led_dir: &Path) {
    write_sysfs(led_dir, "trigger", "none");
    write_sysfs(led_dir, "brightness", "0");
}

fn set_led_offline(led_dir: &Path) {
    write_sysfs(led_dir, "trigger", "timer");
    write_sysfs(led_dir, "delay_on", "250");
    write_sysfs(led_dir, "delay_off", "250");
}

fn main() {
    let led_name = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: wan-led-monitor <led_sysfs_name>");
        eprintln!("Example: wan-led-monitor red:wan");
        process::exit(1);
    });

    let led_dir = Path::new("/sys/class/leds").join(&led_name);
    if !led_dir.is_dir() {
        eprintln!("LED path does not exist: {:?}", led_dir);
        process::exit(1);
    }

    let mut state = NetState::Unknown;

    loop {
        let next = if has_internet() {
            NetState::Online
        } else {
            NetState::Offline
        };

        if next != state {
            match next {
                NetState::Online => set_led_online(&led_dir),
                NetState::Offline => set_led_offline(&led_dir),
                NetState::Unknown => {}
            }
            state = next;
        }

        thread::sleep(POLL_INTERVAL);
    }
}
