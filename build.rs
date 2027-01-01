fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() { resources(); }
}
#[cfg(windows)]
fn resources() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=ui");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set_icon_with_id("assets/folder.ico", "29173") // what Tinderust itself shows for its own program files. Windows uses the lowest number.
        .set("ProductName", "Tinderust")
        .set("FileDescription", "Tinderust")
        .set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo>
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility>
<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness></windowsSettings></application>
</assembly>"#,
        );
    res.compile().expect("could not embed the icon");
}
