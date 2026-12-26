use serde_json::Value;

const WINDOW_CONFIG: &str = "../src-tauri/tauri.conf.json";

fn main() {
    println!("cargo:rerun-if-changed=../ui/dist");
    println!("cargo:rerun-if-changed={WINDOW_CONFIG}");
    println!("cargo:rustc-env=PAGE_CSP={}", page_policy());
}

// ! Only the address of the backend differs: the server writes its own into each answer.
fn page_policy() -> String {
    let config = std::fs::read_to_string(WINDOW_CONFIG).expect("the configuration of the window");
    let config: Value = serde_json::from_str(&config).expect("the window configuration is JSON");
    let policy = config["app"]["security"]["csp"]
        .as_str()
        .expect("the window configuration has `app.security.csp`");

    policy
        .split(';')
        .map(str::trim)
        .filter(|directive| !directive.is_empty() && !directive.starts_with("connect-src"))
        .collect::<Vec<_>>()
        .join("; ")
}
