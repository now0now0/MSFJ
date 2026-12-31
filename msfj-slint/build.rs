use std::collections::HashMap;

fn main() {
    let libraries = HashMap::from([("tempo-ui".into(), tempo_ui::slint_library_path())]);
    let config = slint_build::CompilerConfiguration::new().with_library_paths(libraries);
    slint_build::compile_with_config("ui/main.slint", config).expect("compile Slint UI");

    #[cfg(windows)]
    {
        let _ = embed_resource::compile("assets/icon.rc", embed_resource::NONE);
    }
}
