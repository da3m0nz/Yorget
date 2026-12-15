#![cfg_attr(not(windows), allow(dead_code))]
//! Graphics card detection.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

impl Vendor {
    /// Words that identify this vendor's driver installer by file name.
    pub fn keywords(self) -> &'static [&'static str] {
        match self {
            Vendor::Nvidia => &["nvidia", "geforce"],
            Vendor::Amd => &["amd", "radeon", "adrenalin"],
            Vendor::Intel => &["intel"],
            Vendor::Other => &[],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Gpu {
    pub name: String,
    pub vendor: Vendor,
}

/// Vendor from the PCI id (VEN_10DE …) or, failing that, the name.
pub fn vendor_of(name: &str, pnp: &str) -> Vendor {
    let pnp = pnp.to_uppercase();
    let n = name.to_lowercase();
    if pnp.contains("VEN_10DE") || n.contains("nvidia") {
        Vendor::Nvidia
    } else if pnp.contains("VEN_1002") || pnp.contains("VEN_1022") || n.contains("radeon") || n.contains("amd") {
        Vendor::Amd
    } else if pnp.contains("VEN_8086") || n.contains("intel") {
        Vendor::Intel
    } else {
        Vendor::Other
    }
}

/// Parses `Get-CimInstance Win32_VideoController | Select Name,PNPDeviceID | ConvertTo-Json`
/// (a single object or an array).
pub fn parse_cim_json(json: &str) -> Vec<Gpu> {
    let v: serde_json::Value = match serde_json::from_str(json.trim().trim_start_matches('\u{feff}')) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let items = match v {
        serde_json::Value::Array(a) => a,
        o @ serde_json::Value::Object(_) => vec![o],
        _ => Vec::new(),
    };
    items
        .iter()
        .filter_map(|o| {
            let name = o.get("Name")?.as_str()?.trim().to_string();
            let pnp = o.get("PNPDeviceID").and_then(|p| p.as_str()).unwrap_or("");
            let vendor = vendor_of(&name, pnp);
            // skip virtual / remote display adapters
            if vendor == Vendor::Other && !pnp.to_uppercase().starts_with("PCI") {
                return None;
            }
            Some(Gpu { name, vendor })
        })
        .collect()
}

#[cfg(windows)]
pub fn detect() -> Vec<Gpu> {
    let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-CimInstance Win32_VideoController | Select-Object Name,PNPDeviceID | ConvertTo-Json -Compress";
    match crate::installer::run("powershell.exe", &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script], None) {
        Ok((0, out)) => parse_cim_json(&out),
        _ => Vec::new(),
    }
}

#[cfg(not(windows))]
pub fn detect() -> Vec<Gpu> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_and_many() {
        let one = r#"{"Name":"NVIDIA GeForce RTX 4060","PNPDeviceID":"PCI\\VEN_10DE&DEV_2882"}"#;
        let g = parse_cim_json(one);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].vendor, Vendor::Nvidia);

        let many = r#"[{"Name":"Intel(R) UHD Graphics 770","PNPDeviceID":"PCI\\VEN_8086&DEV_4680"},
                       {"Name":"Microsoft Remote Display Adapter","PNPDeviceID":"SWD\\REMOTEDISPLAYENUM"},
                       {"Name":"AMD Radeon RX 7600","PNPDeviceID":"PCI\\VEN_1002&DEV_7480"}]"#;
        let g = parse_cim_json(many);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].vendor, Vendor::Intel);
        assert_eq!(g[1].vendor, Vendor::Amd);
    }
}
