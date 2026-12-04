use std::{env, fs, path::Path};

const SITE_ORIGIN: &str = "https://thaza-kun.github.io";
const TITLE: &str = "Makmal Bandul";
const SHORT_NAME: &str = "Bandul";
const DESCRIPTION: &str = "Makmal Bandul - Physics pendulum simulation lab";
const MANIFEST_DESCRIPTION: &str =
    "Physics pendulum simulation lab for learning oscillatory motion";
const THEME_COLOR: &str = "#e86c00";
const BACKGROUND_COLOR: &str = "#f8f8f8";
const LANG: &str = "ms";
const LOCALE: &str = "ms_MY";

fn main() {
    let manifest_dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).to_path_buf();
    let config_path = manifest_dir.join("Sycamore.toml");
    let config = fs::read_to_string(&config_path).unwrap();
    let public_url = read_public_url(&config);

    let base_url = format!("{SITE_ORIGIN}{public_url}");
    let og_image = format!("{base_url}icon-512.png");
    let version = format!(
        "{}.{}.{}",
        env::var("CARGO_PKG_VERSION_MAJOR").unwrap(),
        env::var("CARGO_PKG_VERSION_MINOR").unwrap(),
        env::var("CARGO_PKG_VERSION_PATCH").unwrap()
    );
    let app = public_url.trim_matches('/');
    let app = app
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or("app");
    let cache_name = format!("{app}-v{version}");

    let public_dir = manifest_dir.join("public");
    fs::create_dir_all(&public_dir).unwrap();

    let index = render(
        "index.html",
        &[
            ("lang", LANG),
            ("public_url", &public_url),
            ("title", TITLE),
            ("description", DESCRIPTION),
            ("theme_color", THEME_COLOR),
            ("site_url", &base_url),
            ("og_image", &og_image),
            ("locale", LOCALE),
        ],
    );
    write(&public_dir.join("index.html"), &index);

    let sw = render(
        "sw.js",
        &[
            ("cache_name", &cache_name),
            ("base_path", public_url.trim_end_matches('/')),
        ],
    );
    write(&public_dir.join("sw.js"), &sw);

    let manifest = render(
        "manifest.json",
        &[
            ("name", TITLE),
            ("short_name", SHORT_NAME),
            ("description", MANIFEST_DESCRIPTION),
            ("background_color", BACKGROUND_COLOR),
            ("theme_color", THEME_COLOR),
            ("lang", LANG),
        ],
    );
    write(&public_dir.join("manifest.json"), &manifest);

    for path in [
        "templates/index.html",
        "templates/manifest.json",
        "templates/sw.js",
        "Sycamore.toml",
        "Cargo.toml",
        "public/index.html",
        "public/manifest.json",
        "public/sw.js",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
}

fn read_public_url(config: &str) -> String {
    let value = config
        .lines()
        .find_map(|line| line.trim().strip_prefix("public-url"))
        .and_then(|rest| rest.trim_start().strip_prefix('='))
        .and_then(|rest| rest.trim().strip_prefix('"'))
        .and_then(|rest| rest.split('"').next())
        .expect("Sycamore.toml must define public-url");
    let value = value.trim_matches('/');
    if value.is_empty() {
        "/".to_string()
    } else {
        format!("/{value}/")
    }
}

fn render(file: &str, values: &[(&str, &str)]) -> String {
    let template = fs::read_to_string(
        Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap())
            .join("templates")
            .join(file),
    )
    .unwrap();
    values.iter().fold(template, |text, (key, value)| {
        text.replace(&format!("{{{{{key}}}}}"), value)
    })
}

fn write(path: &Path, content: &str) {
    if fs::read_to_string(path).ok().as_deref() != Some(content) {
        fs::write(path, content).unwrap();
    }
}
