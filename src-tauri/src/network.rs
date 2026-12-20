use std::sync::atomic::{AtomicBool, Ordering};

static SESSION_ENDING: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkFingerprint {
    pub gateway: Option<String>,
    pub ssid: Option<String>,
}

impl NetworkFingerprint {
    pub fn key(&self) -> String {
        format!(
            "{}|{}",
            self.gateway.as_deref().unwrap_or("-"),
            self.ssid.as_deref().unwrap_or("-")
        )
    }
}

pub fn mark_session_ending() {
    SESSION_ENDING.store(true, Ordering::SeqCst);
}

pub fn session_ending() -> bool {
    if SESSION_ENDING.load(Ordering::SeqCst) {
        return true;
    }
    #[cfg(windows)]
    {
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                windows_sys::Win32::UI::WindowsAndMessaging::SM_SHUTTINGDOWN,
            ) != 0
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn current_fingerprint() -> NetworkFingerprint {
    if session_ending() {
        return NetworkFingerprint {
            gateway: None,
            ssid: None,
        };
    }
    NetworkFingerprint {
        gateway: default_gateway_v4(),
        ssid: wlan_ssid(),
    }
}

fn default_gateway_v4() -> Option<String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
        use windows_sys::Win32::NetworkManagement::IpHelper::{
            GetIpForwardTable, MIB_IPFORWARDTABLE,
        };

        let mut size = 0u32;
        let first = unsafe { GetIpForwardTable(std::ptr::null_mut(), &mut size, 1) };
        if first != ERROR_INSUFFICIENT_BUFFER || size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        let table = buf.as_mut_ptr() as *mut MIB_IPFORWARDTABLE;
        let status = unsafe { GetIpForwardTable(table, &mut size, 1) };
        if status != 0 {
            return None;
        }
        let table = unsafe { &*table };
        let count = table.dwNumEntries as usize;
        let rows = unsafe { std::slice::from_raw_parts(table.table.as_ptr(), count) };
        let mut best: Option<(u32, u32)> = None;
        for row in rows {
            if !is_default_v4(row) {
                continue;
            }
            let hop = row.dwForwardNextHop;
            if hop == 0 {
                continue;
            }
            let metric = row.dwForwardMetric1;
            if best.map(|(m, _)| metric < m).unwrap_or(true) {
                best = Some((metric, hop));
            }
        }
        let hop = best?.1;
        let b = hop.to_le_bytes();
        Some(format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
fn is_default_v4(row: &windows_sys::Win32::NetworkManagement::IpHelper::MIB_IPFORWARDROW) -> bool {
    row.dwForwardDest == 0 && row.dwForwardMask == 0
}

fn wlan_ssid() -> Option<String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::HANDLE;
        use windows_sys::Win32::NetworkManagement::WiFi::{
            wlan_interface_state_connected, wlan_intf_opcode_current_connection, WlanCloseHandle,
            WlanEnumInterfaces, WlanFreeMemory, WlanOpenHandle, WlanQueryInterface,
            WLAN_CONNECTION_ATTRIBUTES, WLAN_INTERFACE_INFO, WLAN_INTERFACE_INFO_LIST,
        };

        let mut negotiated = 0u32;
        let mut handle: HANDLE = std::ptr::null_mut();
        let open = unsafe { WlanOpenHandle(2, std::ptr::null(), &mut negotiated, &mut handle) };
        if open != 0 || handle.is_null() {
            return None;
        }

        let mut list_ptr: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        let listed = unsafe { WlanEnumInterfaces(handle, std::ptr::null(), &mut list_ptr) };
        if listed != 0 || list_ptr.is_null() {
            unsafe {
                WlanCloseHandle(handle, std::ptr::null());
            }
            return None;
        }

        let mut ssid = None;
        unsafe {
            let list = &*list_ptr;
            let count = list.dwNumberOfItems as usize;
            let items = std::slice::from_raw_parts(list.InterfaceInfo.as_ptr(), count);
            for item in items {
                if item.isState != wlan_interface_state_connected {
                    continue;
                }
                if let Some(found) = query_ssid(handle, item) {
                    ssid = Some(found);
                    break;
                }
            }
            WlanFreeMemory(list_ptr as *const _);
            WlanCloseHandle(handle, std::ptr::null());
        }
        ssid
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
unsafe fn query_ssid(
    handle: windows_sys::Win32::Foundation::HANDLE,
    item: &windows_sys::Win32::NetworkManagement::WiFi::WLAN_INTERFACE_INFO,
) -> Option<String> {
    use windows_sys::Win32::NetworkManagement::WiFi::{
        wlan_intf_opcode_current_connection, WlanFreeMemory, WlanQueryInterface,
        WLAN_CONNECTION_ATTRIBUTES,
    };

    let mut size = 0u32;
    let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut value_type = 0;
    let status = WlanQueryInterface(
        handle,
        &item.InterfaceGuid,
        wlan_intf_opcode_current_connection,
        std::ptr::null(),
        &mut size,
        &mut data,
        &mut value_type,
    );
    if status != 0 || data.is_null() {
        return None;
    }
    let attrs = &*(data as *const WLAN_CONNECTION_ATTRIBUTES);
    let ssid = &attrs.wlanAssociationAttributes.dot11Ssid;
    let len = (ssid.uSSIDLength as usize).min(ssid.ucSSID.len());
    let text = String::from_utf8_lossy(&ssid.ucSSID[..len])
        .trim()
        .to_string();
    WlanFreeMemory(data);
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_key_uses_placeholders() {
        let fp = NetworkFingerprint {
            gateway: None,
            ssid: None,
        };
        assert_eq!(fp.key(), "-|-");
    }
}
