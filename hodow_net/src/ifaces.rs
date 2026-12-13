//! Network interfaces as the kernel reports them in `/sys/class/net`, and how their error counters moved during a run.

use std::collections::BTreeMap;
use std::fs;
use std::net::IpAddr;
use std::path::Path;

/// Counters that grow when the hardware, the cable or the driver loses or damages frames
pub const ERROR_COUNTERS: [&str; 10] = [
    "rx_errors",
    "tx_errors",
    "rx_crc_errors",
    "rx_frame_errors",
    "rx_fifo_errors",
    "rx_missed_errors",
    "rx_dropped",
    "tx_dropped",
    "tx_carrier_errors",
    "collisions",
];

#[derive(Clone, Debug, Default)]
pub struct Interface {
    pub name: String,
    /// Backed by a device (a NIC), not a bridge, veth or loopback
    pub physical: bool,
    pub operstate: Option<String>,
    pub carrier: Option<bool>,
    pub speed_mbit: Option<u32>,
    pub duplex: Option<String>,
    pub mtu: Option<u32>,
    pub driver: Option<String>,
    pub counters: BTreeMap<&'static str, u64>,
}

impl Interface {
    pub fn describe(&self) -> String {
        let mut parts = vec![self.operstate.clone().unwrap_or_else(|| "state unknown".into())];
        if let Some(speed) = self.speed_mbit {
            parts.push(format!("{speed} Mbit/s"));
        }
        if let Some(duplex) = &self.duplex {
            parts.push(format!("{duplex} duplex"));
        }
        if let Some(mtu) = self.mtu {
            parts.push(format!("mtu {mtu}"));
        }
        if let Some(driver) = &self.driver {
            parts.push(format!("driver {driver}"));
        }
        parts.join(", ")
    }
}

fn read(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

pub fn interfaces() -> Vec<Interface> {
    interfaces_in(Path::new("/sys/class/net"))
}

pub fn interfaces_in(root: &Path) -> Vec<Interface> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found: Vec<Interface> = entries
        .filter_map(Result::ok)
        .map(|entry| {
            let dir = entry.path();
            let number = |file: &str| read(&dir.join(file)).and_then(|text| text.parse::<u32>().ok());
            Interface {
                name: entry.file_name().to_string_lossy().into_owned(),
                physical: dir.join("device").exists(),
                operstate: read(&dir.join("operstate")),
                carrier: read(&dir.join("carrier")).map(|text| text == "1"),
                // The kernel reports -1 for an unknown speed
                speed_mbit: number("speed"),
                duplex: read(&dir.join("duplex")).filter(|text| text != "unknown"),
                mtu: number("mtu"),
                driver: fs::read_link(dir.join("device/driver"))
                    .ok()
                    .and_then(|target| target.file_name().map(|name| name.to_string_lossy().into_owned())),
                counters: ERROR_COUNTERS
                    .iter()
                    .filter_map(|&counter| {
                        read(&dir.join("statistics").join(counter))
                            .and_then(|text| text.parse::<u64>().ok())
                            .map(|value| (counter, value))
                    })
                    .collect(),
            }
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// Every error counter that grew between two snapshots: (interface, counter, how much)
pub fn counter_growth(before: &[Interface], after: &[Interface]) -> Vec<(String, &'static str, u64)> {
    let mut grown = Vec::new();
    for now in after {
        let Some(then) = before.iter().find(|candidate| candidate.name == now.name) else {
            continue;
        };
        for (&counter, &value) in &now.counters {
            let delta = value.saturating_sub(then.counters.get(counter).copied().unwrap_or(value));
            if delta > 0 {
                grown.push((now.name.clone(), counter, delta));
            }
        }
    }
    grown
}

/// The interface that owns `ip`, so a test against a peer can tell which NIC carried the traffic
#[cfg(target_os = "linux")]
pub fn interface_of(ip: IpAddr) -> Option<String> {
    let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
    if unsafe { libc::getifaddrs(&raw mut list) } != 0 {
        return None;
    }
    let mut found = None;
    let mut at = list;
    while !at.is_null() && found.is_none() {
        let entry = unsafe { &*at };
        if !entry.ifa_addr.is_null() {
            let family = i32::from(unsafe { (*entry.ifa_addr).sa_family });
            let address = match family {
                libc::AF_INET => {
                    let sin = unsafe { &*entry.ifa_addr.cast::<libc::sockaddr_in>() };
                    Some(IpAddr::from(sin.sin_addr.s_addr.to_ne_bytes()))
                }
                libc::AF_INET6 => {
                    let sin6 = unsafe { &*entry.ifa_addr.cast::<libc::sockaddr_in6>() };
                    Some(IpAddr::from(sin6.sin6_addr.s6_addr))
                }
                _ => None,
            };
            if address == Some(ip) {
                found = Some(
                    unsafe { std::ffi::CStr::from_ptr(entry.ifa_name) }
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
        at = entry.ifa_next;
    }
    unsafe { libc::freeifaddrs(list) };
    found
}

#[cfg(not(target_os = "linux"))]
pub fn interface_of(_ip: IpAddr) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn reads_a_fake_sysfs_and_finds_grown_counters() {
        let root = std::env::temp_dir().join(format!("hodow_net_ifaces_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        write(&root.join("eth0/operstate"), "up\n");
        write(&root.join("eth0/speed"), "1000\n");
        write(&root.join("eth0/duplex"), "full\n");
        write(&root.join("eth0/carrier"), "1\n");
        write(&root.join("eth0/device/placeholder"), "");
        write(&root.join("eth0/statistics/rx_crc_errors"), "3\n");
        write(&root.join("lo/operstate"), "unknown\n");
        let before = interfaces_in(&root);
        write(&root.join("eth0/statistics/rx_crc_errors"), "10\n");
        let after = interfaces_in(&root);
        assert_eq!(before.len(), 2);
        assert!(before[0].physical && !before[1].physical);
        assert_eq!(before[0].speed_mbit, Some(1000));
        assert_eq!(before[0].describe(), "up, 1000 Mbit/s, full duplex");
        assert_eq!(
            counter_growth(&before, &after),
            vec![("eth0".to_string(), "rx_crc_errors", 7)]
        );
        fs::remove_dir_all(&root).unwrap();
    }
}
