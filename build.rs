fn main() {
    embed_keyboard();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/yorget.ico");
        res.set("ProductName", "یورگت");
        res.set("FileDescription", "یورگت");
        res.set_manifest(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security><requestedPrivileges>
      <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
    </requestedPrivileges></security>
  </trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
    </windowsSettings>
  </application>
  <dependency><dependentAssembly>
    <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
  </dependentAssembly></dependency>
</assembly>"#);
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon/manifest not embedded: {e}");
        }
    }
}

/// Writes keyboard_dlls.rs with the layout DLLs that keyboard/out holds
/// (built by keyboard/build.cmd in CI, or keyboard/Makefile with mingw).
fn embed_keyboard() {
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let mut code = String::new();
    for (name, dir) in [("X64", "x64"), ("ARM64", "arm64"), ("WOW64", "wow64")] {
        let path = root.join("keyboard").join("out").join(dir).join("kbdfapl.dll");
        println!("cargo:rerun-if-changed={}", path.display());
        if path.is_file() {
            code += &format!("pub const {name}: Option<&[u8]> = Some(include_bytes!({:?}));\n", path.display().to_string());
        } else {
            code += &format!("pub const {name}: Option<&[u8]> = None;\n");
        }
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("keyboard_dlls.rs");
    std::fs::write(out, code).unwrap();
}
