//! The two ethtool queries that need the `SIOCETHTOOL` ioctl. Both answer `None` when the kernel, the driver or the permissions
//! do not allow it: whether it works is decided at run time, never assumed.

use std::ffi::c_void;

const SIOCETHTOOL: u32 = 0x8946;
const ETHTOOL_GDRVINFO: u32 = 0x03;
const ETHTOOL_GLINK: u32 = 0x0a;

#[repr(C)]
struct Ifreq {
    name: [u8; 16],
    data: *mut c_void,
    // The kernel copies a whole `struct ifreq`, whose size differs between ABIs
    _union_tail: [u8; 24],
}

#[repr(C)]
struct DriverInfoRaw {
    cmd: u32,
    driver: [u8; 32],
    version: [u8; 32],
    fw_version: [u8; 32],
    bus_info: [u8; 32],
    erom_version: [u8; 32],
    reserved: [u8; 12],
    counts: [u32; 5],
}

#[repr(C)]
struct LinkRaw {
    cmd: u32,
    data: u32,
}

#[derive(Clone, Debug)]
pub struct DriverInfo {
    pub driver: String,
    pub version: String,
    pub firmware: String,
    pub bus: String,
}

fn text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

fn query<T>(interface: &str, payload: &mut T) -> bool {
    if interface.len() >= 16 {
        return false;
    }
    let mut name = [0u8; 16];
    name[..interface.len()].copy_from_slice(interface.as_bytes());
    let mut request = Ifreq {
        name,
        data: std::ptr::from_mut(payload).cast(),
        _union_tail: [0; 24],
    };
    let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return false;
    }
    let result = unsafe { libc::ioctl(fd, SIOCETHTOOL as _, &mut request) };
    unsafe { libc::close(fd) };
    result == 0
}

pub fn driver_info(interface: &str) -> Option<DriverInfo> {
    let mut raw = DriverInfoRaw {
        cmd: ETHTOOL_GDRVINFO,
        driver: [0; 32],
        version: [0; 32],
        fw_version: [0; 32],
        bus_info: [0; 32],
        erom_version: [0; 32],
        reserved: [0; 12],
        counts: [0; 5],
    };
    query(interface, &mut raw).then(|| DriverInfo {
        driver: text(&raw.driver),
        version: text(&raw.version),
        firmware: text(&raw.fw_version),
        bus: text(&raw.bus_info),
    })
}

/// Whether the driver itself says there is a link
pub fn link_detected(interface: &str) -> Option<bool> {
    let mut raw = LinkRaw {
        cmd: ETHTOOL_GLINK,
        data: 0,
    };
    query(interface, &mut raw).then_some(raw.data != 0)
}
