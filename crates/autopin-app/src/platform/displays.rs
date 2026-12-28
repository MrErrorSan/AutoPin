//! The connected displays, recognised by model and serial number (A5).
use super::{registry, text};
use autopin_core::engine::Display;
use std::collections::BTreeMap;
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::POINTL;

/// The displays from left to right, each with its GDI name (`\\.\DISPLAY1`). Empty when Windows can't say.
pub fn connected() -> Vec<(String, Display)> {
    let Some((paths, modes)) = active_paths() else { return vec![] };
    struct Found {
        position: POINTL,
        size: (u32, u32),
        /// Several when displays are mirrored.
        monitors: Vec<Monitor>,
    }
    let mut found: BTreeMap<String, Found> = BTreeMap::new();
    for path in &paths {
        // SAFETY: without QDC_VIRTUAL_MODE_AWARE the plain mode index is the valid union member, and a source index
        // points at a source mode.
        let mode = unsafe {
            let Some(info) = modes.get(path.sourceInfo.Anonymous.modeInfoIdx as usize) else { continue };
            info.Anonymous.sourceMode
        };
        let Some(gdi) = source_name(path) else { continue };
        let entry = found.entry(gdi).or_insert(Found {
            position: mode.position,
            size: (mode.width, mode.height),
            monitors: vec![],
        });
        entry.monitors.extend(monitor(path));
    }
    let all: Vec<String> = found.values().flat_map(|f| f.monitors.iter().map(Monitor::id)).collect();
    let mut displays: Vec<(POINTL, String, Display)> = found
        .into_iter()
        .map(|(gdi, f)| {
            // Two of the same model and serial: tell them apart by port.
            let id = |m: &Monitor| {
                let id = m.id();
                if all.iter().filter(|x| **x == id).count() > 1 { format!("{id}@{}", m.port) } else { id }
            };
            let join = |parts: Vec<String>, by: &str| parts.join(by);
            let primary = if (f.position.x, f.position.y) == (0, 0) { "Primary, " } else { "" };
            let display = Display {
                id: join(f.monitors.iter().map(id).collect(), "+"),
                name: join(f.monitors.iter().map(|m| m.name.clone()).collect(), " and "),
                detail: format!("{primary}{} x {}", f.size.0, f.size.1),
                laptop: f.monitors.iter().any(|m| m.built_in),
                large: f.size.0 > 2560,
            };
            (f.position, gdi, display)
        })
        .collect();
    displays.sort_by_key(|(p, ..)| (p.x, p.y));
    displays.into_iter().map(|(_, gdi, d)| (gdi, d)).collect()
}

struct Monitor {
    model: String,
    port: String,
    serial: Option<String>,
    name: String,
    built_in: bool,
}

impl Monitor {
    fn id(&self) -> String {
        match &self.serial {
            Some(serial) => format!("{}:{serial}", self.model),
            None => format!("{}@{}", self.model, self.port),
        }
    }
}

fn active_paths() -> Option<(Vec<DISPLAYCONFIG_PATH_INFO>, Vec<DISPLAYCONFIG_MODE_INFO>)> {
    // The set can change between the two calls: try again with the new sizes.
    for _ in 0..3 {
        let (mut p, mut m) = (0, 0);
        // SAFETY: the counts always describe the buffers they are passed with.
        unsafe {
            GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut p, &mut m).ok().ok()?;
            let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); p as usize];
            let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize];
            let (pp, mp) = (paths.as_mut_ptr(), modes.as_mut_ptr());
            if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut p, pp, &mut m, mp, None).is_ok() {
                paths.truncate(p as usize);
                modes.truncate(m as usize);
                return Some((paths, modes));
            }
        }
    }
    None
}

fn source_name(path: &DISPLAYCONFIG_PATH_INFO) -> Option<String> {
    let mut info = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
    info.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
    info.header.size = size_of_val(&info) as u32;
    info.header.adapterId = path.sourceInfo.adapterId;
    info.header.id = path.sourceInfo.id;
    // SAFETY: the header describes the struct it heads.
    (unsafe { DisplayConfigGetDeviceInfo(&mut info.header) } == 0).then(|| text(&info.viewGdiDeviceName))
}

fn monitor(path: &DISPLAYCONFIG_PATH_INFO) -> Option<Monitor> {
    let mut info = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
    info.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
    info.header.size = size_of_val(&info) as u32;
    info.header.adapterId = path.targetInfo.adapterId;
    info.header.id = path.targetInfo.id;
    // SAFETY: as above.
    if unsafe { DisplayConfigGetDeviceInfo(&mut info.header) } != 0 {
        return None;
    }
    // \\?\DISPLAY#HPN3469#5&19396927&0&UID257#{guid}
    let device = text(&info.monitorDevicePath);
    let mut parts = device.split('#').skip(1);
    let (model, port) = (parts.next()?.to_string(), parts.next()?.to_string());
    let key = format!(r"SYSTEM\CurrentControlSet\Enum\DISPLAY\{model}\{port}\Device Parameters");
    let built_in = [
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
    ]
    .contains(&info.outputTechnology);
    let friendly = text(&info.monitorFriendlyDeviceName);
    let name = match friendly.trim() {
        _ if built_in => "Built-in display".to_string(),
        "" => model.clone(),
        name => name.to_string(),
    };
    let serial = registry(&key, "EDID").and_then(|edid| edid_serial(&edid));
    Some(Monitor { model, port, serial, name, built_in })
}

/// The serial number text of an EDID block, or its serial number field. None for the usual placeholders.
fn edid_serial(edid: &[u8]) -> Option<String> {
    let edid = edid.get(..128)?;
    let real = |s: &str| s.chars().any(|c| c.is_ascii_alphanumeric() && c != '0');
    let descriptors = [54, 72, 90, 108].map(|at| &edid[at..at + 18]);
    let written = descriptors.iter().find(|d| d[..4] == [0, 0, 0, 0xff]).map(|d| {
        d[5..].iter().take_while(|&&b| b != b'\n').map(|&b| b as char).collect::<String>().trim().to_string()
    });
    if let Some(serial) = written.filter(|s| real(s)) {
        return Some(serial);
    }
    match u32::from_le_bytes(edid[12..16].try_into().ok()?) {
        0 | 1 | 0x0101_0101 | u32::MAX => None,
        n => Some(n.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A5: a wrong serial makes AutoPin forget a display, or take one display for another.
    #[test]
    fn serials_come_from_the_edid_and_placeholders_do_not_count() {
        let mut edid = vec![0u8; 128];
        assert_eq!(edid_serial(&edid), None);
        assert_eq!(edid_serial(&edid[..64]), None);
        edid[12..16].copy_from_slice(&0x0101_0101u32.to_le_bytes());
        assert_eq!(edid_serial(&edid), None);
        edid[12..16].copy_from_slice(&123_456u32.to_le_bytes());
        assert_eq!(edid_serial(&edid).as_deref(), Some("123456"));
        edid[72..90].copy_from_slice(b"\0\0\0\xff\0CNK0000001\n  ");
        assert_eq!(edid_serial(&edid).as_deref(), Some("CNK0000001"));
        edid[72..90].copy_from_slice(b"\0\0\0\xff\x000000000000000");
        assert_eq!(edid_serial(&edid).as_deref(), Some("123456"));
    }
}
