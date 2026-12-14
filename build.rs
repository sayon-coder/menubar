use std::path::Path;

fn main() {
    const BIN: &str = "AutumnBar";
    const RESOURCE: &str = "assets/AutumnBar.res";
    println!("cargo:rerun-if-changed=assets/AutumnBar.rc");
    println!("cargo:rerun-if-changed=assets/AutumnBar.ico");
    println!("cargo:rerun-if-changed=assets/AutumnBar.res");

    let resource_path = Path::new(RESOURCE);
    if let Ok(abs) = std::fs::canonicalize(resource_path) {
        // Strip the Windows extended path prefix so MSVC link.exe accepts the path.
        let path = abs.to_string_lossy();
        let clean = path.strip_prefix(r"\\?\").unwrap_or(&path);
        println!("cargo:rustc-link-arg-bin={BIN}={clean}");
    }
}
