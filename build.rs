fn main() {
    // why: #[cfg(windows)] in a build script tests the host, not the target.
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app-icon/gpui-starter.ico");
        res.compile()
            .expect("embed assets/app-icon/gpui-starter.ico");
        println!("cargo:rerun-if-changed=assets/app-icon/gpui-starter.ico");
    }
}
