fn main() {
    // Identifiants OAuth injectés au build de release (secrets GitHub).
    println!("cargo:rerun-if-env-changed=RDV_GOOGLE_CLIENT_ID");
    println!("cargo:rerun-if-env-changed=RDV_GOOGLE_CLIENT_SECRET");
    tauri_build::build();
}
