fn main() {
    // The addons that come with avalon are built into it (src/addons).
    println!("cargo:rerun-if-changed=../addons");
    tauri_build::build()
}
