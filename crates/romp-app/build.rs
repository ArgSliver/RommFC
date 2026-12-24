fn parse_github_repo(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('/').trim_end_matches(".git");
    let path = if let Some(rest) = trimmed.strip_prefix("https://github.com/") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix("http://github.com/") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix("git@github.com:") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix("ssh://git@github.com/") {
        rest
    } else {
        trimmed
    };
    let mut parts = path.split('/');
    let owner = parts.next()?.trim();
    let repo = parts.next()?.trim();
    if owner.is_empty() || repo.is_empty() || parts.next().is_some() {
        return None;
    }
    let slug = format!("{owner}/{repo}");
    if slug.eq_ignore_ascii_case("RompEmu/RomP") {
        return None;
    }
    Some(slug)
}

fn detect_github_repo() -> String {
    if let Ok(env_repo) = std::env::var("GITHUB_REPOSITORY") {
        if let Some(slug) = parse_github_repo(&env_repo) {
            return slug;
        }
    }
    if let Ok(out) = std::process::Command::new("git")
        .args(["remote", "get-url", "origin"])
        .output()
    {
        if out.status.success() {
            if let Ok(url) = String::from_utf8(out.stdout) {
                if let Some(slug) = parse_github_repo(&url) {
                    return slug;
                }
            }
        }
    }
    String::new()
}

fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_bundled_translations("translations")
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/main.slint", config).expect("compile slint ui");
    println!("cargo:rerun-if-changed=translations");
    println!("cargo:rerun-if-env-changed=GITHUB_REPOSITORY");
    println!(
        "cargo:rustc-env=ROMMFC_GITHUB_REPO={}",
        detect_github_repo()
    );
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .compile()
        .expect("compile windows resources");
}
