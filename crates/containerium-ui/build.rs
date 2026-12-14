fn main() {
    println!("cargo:rerun-if-changed=containerium.rc");
    println!("cargo:rerun-if-changed=../../data/icons/containerium.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("containerium.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("failed to embed the Containerium Windows icon");
    }
}
