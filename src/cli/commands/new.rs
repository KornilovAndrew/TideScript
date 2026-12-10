use std::fs;
use std::path::Path;

const MAIN_TD: &str = include_str!("../templates/main.td");
const REEF_TOML: &str = include_str!("../templates/reef.toml");

pub fn run(name: &str) {
    let root = Path::new(name);

    if root.exists() {
        eprintln!("This folder {} already exists!", name);
        return;
    }

    let src_dir = root.join("src");
    if let Err(e) = fs::create_dir_all(&src_dir) {
        eprintln!("Error creating directories: {}", e);
        return;
    }

    let config_content = REEF_TOML.replace("{{name}}", name);
    if let Err(e) = fs::write(root.join("reef.toml"), config_content) {
        eprintln!("Error creating reef.toml: {}", e);
        return;
    }

    if let Err(e) = fs::write(src_dir.join("main.td"), MAIN_TD) {
        eprintln!("Error creating main.td: {}", e);
        return;
    }
}