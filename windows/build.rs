//! Build script Windows: ikon aplikasi + VERSIONINFO (winres).
//! Diabaikan di platform lain; CI Windows adalah satu-satunya target resmi.

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/app.ico");
        res.set("ProductName", "Unimal One");
        res.set("FileDescription", "Unimal One — Academic Companion (Portable)");
        res.set("CompanyName", "Unimal One");
        res.set("LegalCopyright", "Apache-2.0 — unofficial student companion");
        res.set_version_info(
            winres::VersionInfo::VI_PRODUCT_VERSION,
            0x0001_0000_0000_0000,
        );
        res.set_version_info(
            winres::VersionInfo::VI_FILE_VERSION,
            0x0001_0000_0000_0000,
        );
        if let Err(err) = res.compile() {
            println!("cargo:warning=winres gagal: {err}");
        }
    }
}
