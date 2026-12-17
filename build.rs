fn main() {
    println!("cargo:rerun-if-changed=assets/veillecourrier.rc");
    println!("cargo:rerun-if-changed=assets/veillecourrier.ico");
    println!("cargo:rerun-if-changed=assets/veillecourrier.manifest");
    println!("cargo:rerun-if-changed=docs/aide_fr.md");
    println!("cargo:rerun-if-changed=docs/aide_en.md");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/veillecourrier.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}
