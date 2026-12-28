// The .exe embeds the app icon and version info: Explorer, the Start menu and the taskbar take the icon from the file.
use std::path::PathBuf;

fn main() {
    let assets = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets");
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_include_paths(vec![assets.clone()]);
    slint_build::compile_with_config("ui/app.slint", config).unwrap();

    let icon = assets.join("autopin.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    winresource::WindowsResource::new()
        .set_icon(icon.to_str().unwrap())
        .set("ProductName", "AutoPin")
        .set("FileDescription", "AutoPin")
        .set("LegalCopyright", "GPL-3.0-or-later")
        .compile()
        .expect("embed the Windows icon and version info (needs rc.exe from the Windows SDK)");
}
