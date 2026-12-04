fn main() {
    println!("cargo:rerun-if-env-changed=PETQUEST_DLC");
    let only = std::env::var("PETQUEST_DLC").ok();
    println!("cargo:rerun-if-changed=DLC");
    for (cfg, file) in [("cat_actions", "DLC/cat_actions.rs"), ("cat_interactions", "DLC/cat_interactions.rs"), ("cat_ball", "DLC/cat_ball.rs")] {
        println!("cargo:rustc-check-cfg=cfg({cfg})");
        println!("cargo:rerun-if-changed={file}");
        if std::path::Path::new(file).exists() && only.as_deref().is_none_or(|o| o.split(',').any(|x| x.trim() == cfg)) {
            println!("cargo:rustc-cfg={cfg}");
        }
    }
    println!("cargo:rerun-if-changed=assets/petquest.rc");
    println!("cargo:rerun-if-changed=assets/petquest.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/petquest.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
