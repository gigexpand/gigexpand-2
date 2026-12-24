fn main() {
    // Lets tests find the sidecar `binaries/rclone-<target-triple>` by default.
    println!(
        "cargo:rustc-env=GIGEXPAND_TARGET_TRIPLE={}",
        std::env::var("TARGET").expect("cargo sets TARGET")
    );
    tauri_build::build()
}
