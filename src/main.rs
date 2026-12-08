mod out;

use clap::{CommandFactory, Parser, Subcommand};
use out::Out;
use serde_json::{Map, Value, json};
use std::path::Path;
use std::process::ExitCode;

const REPO_OWNER: &str = "jeffersongoncalves";
const REPO_NAME: &str = "laravel-package-rust";

/// Scaffold new open-source Laravel packages with git already configured.
#[derive(Parser)]
#[command(name = "laravel-package", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Scaffold a new open-source Laravel package: directory skeleton, boilerplate files, CI workflows, and a git repo on main with the first commit made.
    Create(CreateArgs),
    /// Update the laravel-package CLI to the latest version
    SelfUpdate {
        /// Only check for updates without installing
        #[arg(long)]
        check: bool,
    },
}

/// Fully non-interactive: every input comes from arguments/options so an AI
/// agent (or any script) can call this without a TTY. Never prompt here.
#[derive(clap::Args, Default)]
struct CreateArgs {
    /// vendor/package, e.g. jeffersongoncalves/laravel-cep
    vendor_package: String,
    /// short description of the package
    description: Option<String>,
    /// target directory (default: ./<package> under cwd)
    #[arg(long)]
    path: Option<String>,
    /// PSR-4 root namespace, e.g. "JeffersonGoncalves\PostHog" (default: StudlyVendor\StudlyPackage)
    #[arg(long)]
    namespace: Option<String>,
    /// comma-separated composer keywords (default: laravel,<package>)
    #[arg(long)]
    keywords: Option<String>,
    /// extra runtime deps, comma-separated name:constraint
    #[arg(long)]
    require: Option<String>,
    /// defaults to `git config user.name`
    #[arg(long)]
    author: Option<String>,
    /// defaults to `git config user.email`
    #[arg(long)]
    email: Option<String>,
    /// skip git init/commit
    #[arg(long)]
    no_git: bool,
    /// print planned actions, write nothing
    #[arg(long)]
    dry_run: bool,
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            // Like Symfony Console: usage errors exit 1, help/version exit 0.
            return ExitCode::from(u8::from(e.use_stderr()));
        }
    };
    let out = Out::new();
    let ok = match cli.command {
        None => {
            let _ = Cli::command().print_help();
            true
        }
        Some(Command::Create(args)) => match create(&out, &args) {
            Ok(ok) => ok,
            Err(e) => {
                out.error(&e);
                false
            }
        },
        Some(Command::SelfUpdate { check }) => self_update(&out, check),
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// PHP truthiness of a string: "" and "0" are false.
fn truthy(s: &str) -> bool {
    !s.is_empty() && s != "0"
}

/// `$a ?: $b` for optional string options.
fn or(value: Option<&str>, fallback: impl FnOnce() -> String) -> String {
    match value {
        Some(v) if truthy(v) => v.to_string(),
        _ => fallback(),
    }
}

/// PHP's `trim()`: only " \t\n\r\0\x0B".
fn php_trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

/// `explode(',', $s)` trimmed, falsy entries dropped (array_filter).
fn list(s: Option<&str>) -> Vec<String> {
    s.unwrap_or("")
        .split(',')
        .map(php_trim)
        .filter(|s| truthy(s))
        .map(String::from)
        .collect()
}

/// `Scaffold::studly()`: ucwords over `-`/`_`/space-separated words, separators removed.
fn studly(value: &str) -> String {
    let spaced = value.replace(['-', '_'], " ");
    let mut upper = true;
    let mut out = String::with_capacity(spaced.len());
    for c in spaced.chars() {
        out.push(if upper { c.to_ascii_uppercase() } else { c });
        upper = matches!(c, ' ' | '\t' | '\r' | '\n' | '\x0C' | '\x0B');
    }
    out.replace(['-', '_', ' '], "")
}

/// HOME, then USERPROFILE, then HOMEDRIVE+HOMEPATH: the first that is a
/// directory wins, else the first that is set, else the working directory.
fn home_dir() -> String {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let (drive, path) = (var("HOMEDRIVE"), var("HOMEPATH"));
    let candidates = [
        var("HOME"),
        var("USERPROFILE"),
        if drive.is_empty() || path.is_empty() {
            String::new()
        } else {
            drive + &path
        },
    ];
    let pick = candidates
        .iter()
        .find(|c| !c.is_empty() && Path::new(c).is_dir())
        .or_else(|| candidates.iter().find(|c| !c.is_empty()))
        .cloned()
        .unwrap_or_else(|| {
            std::env::current_dir()
                .map(|d| d.to_string_lossy().into_owned())
                .unwrap_or_else(|_| ".".into())
        });
    pick.trim_end_matches(['/', '\\']).to_string()
}

/// `~/.package/vendornamespace.json` (or PACKAGE_NAMESPACES_FILE), shared with
/// filament-plugin-cli: a flat `slug => Casing` object. Missing or malformed
/// files are an empty map.
fn namespaces() -> Map<String, Value> {
    let file = std::env::var("PACKAGE_NAMESPACES_FILE")
        .ok()
        .filter(|f| !f.is_empty())
        .unwrap_or_else(|| {
            let sep = std::path::MAIN_SEPARATOR;
            format!("{}{sep}.package{sep}vendornamespace.json", home_dir())
        });
    let Ok(Value::Object(decoded)) = std::fs::read_to_string(file)
        .map_err(|_| ())
        .and_then(|raw| serde_json::from_str(&raw).map_err(|_| ()))
    else {
        return Map::new();
    };
    decoded
        .into_iter()
        // PHP turns integer-like keys into ints, which the original skips.
        .filter(|(slug, casing)| {
            !slug.is_empty()
                && slug.parse::<i64>().map_or(true, |n| n.to_string() != *slug)
                && casing.as_str().is_some_and(|c| !c.is_empty())
        })
        .map(|(slug, casing)| (slug.to_ascii_lowercase(), casing))
        .collect()
}

fn segment(map: &Map<String, Value>, slug: &str) -> String {
    map.get(&slug.to_ascii_lowercase())
        .and_then(Value::as_str)
        .map_or_else(|| studly(slug), String::from)
}

/// laravel-cep => Vendor\Cep. The `laravel-` prefix is dropped to mirror
/// spatie/laravel-package-tools' shortName().
fn root_namespace(map: &Map<String, Value>, vendor: &str, package: &str) -> String {
    let name = segment(map, package.strip_prefix("laravel-").unwrap_or(package));
    let name = if truthy(&name) {
        name
    } else {
        "Package".into()
    };
    format!("{}\\{name}", segment(map, vendor))
}

/// Replace `{KEY}` placeholders in one pass, so values are never re-expanded.
fn render(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        match vars
            .iter()
            .find(|(k, _)| rest[1..].starts_with(k) && rest[1 + k.len()..].starts_with('}'))
        {
            Some((k, v)) => {
                out.push_str(v);
                rest = &rest[k.len() + 2..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `json_encode(..., JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE)`.
fn php_json(value: &Value) -> String {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    serde::Serialize::serialize(value, &mut ser).expect("serializing a Value cannot fail");
    // PHP still escapes the two line terminators without JSON_UNESCAPED_LINE_TERMINATORS.
    String::from_utf8(buf)
        .expect("serde_json writes UTF-8")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

/// Current year in UTC (PHP's `date('Y')` with the default timezone).
fn year() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    // Howard Hinnant's civil_from_days.
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    yoe + era * 400 + i64::from(mp >= 10)
}

fn git_config(key: &str) -> String {
    std::process::Command::new("git")
        .args(["config", "--get", key])
        .output()
        .map(|o| php_trim(&String::from_utf8_lossy(&o.stdout)).to_string())
        .unwrap_or_default()
}

#[allow(clippy::too_many_arguments)] // ponytail: one call site, a struct would only rename the list
fn composer_json(
    vendor: &str,
    package: &str,
    description: &str,
    keywords: Vec<String>,
    require_opt: Option<&str>,
    author: &str,
    email: &str,
    namespace: &str,
    class: &str,
) -> Value {
    let mut extra = Map::new();
    for dep in list(require_opt) {
        let (name, constraint) = dep.split_once(':').unwrap_or((&dep, "*"));
        extra.insert(php_trim(name).into(), php_trim(constraint).into());
    }
    let mut require = Map::new();
    require.insert("php".into(), "^8.2".into());
    require.insert("spatie/laravel-package-tools".into(), "^1.16".into());
    // Only default to illuminate/contracts when --require names no illuminate/* itself.
    if !extra.keys().any(|k| k.starts_with("illuminate/")) {
        require.insert("illuminate/contracts".into(), "^12.0|^13.0".into());
    }
    // array_merge: existing keys keep their position, new ones append.
    require.extend(extra);
    let keywords = if keywords.is_empty() {
        vec!["laravel".to_string(), package.to_string()]
    } else {
        keywords
    };

    json!({
        "name": format!("{vendor}/{package}"),
        "description": description,
        "keywords": keywords,
        "homepage": format!("https://github.com/{vendor}/{package}"),
        "license": "MIT",
        "type": "library",
        "authors": [{"name": author, "email": email, "role": "Developer"}],
        "require": require,
        "require-dev": {
            "larastan/larastan": "^3.0",
            "laravel/pint": "^1.24",
            "orchestra/testbench": "^10.0|^11.0",
            "pestphp/pest": "^3.0|^4.0",
            "pestphp/pest-plugin-laravel": "^3.0|^4.0",
        },
        "autoload": {"psr-4": {format!("{namespace}\\"): "src/"}},
        "autoload-dev": {"psr-4": {format!("{namespace}\\Tests\\"): "tests/"}},
        "scripts": {
            "post-autoload-dump": "@php ./vendor/bin/testbench package:discover --ansi",
            "test": "vendor/bin/pest",
            "test-coverage": "vendor/bin/pest --coverage",
            "format": "vendor/bin/pint",
            "analyse": "vendor/bin/phpstan analyse",
        },
        "config": {
            "sort-packages": true,
            "allow-plugins": {
                "pestphp/pest-plugin": true,
                "phpstan/extension-installer": true,
            },
        },
        "extra": {
            "laravel": {
                "providers": [format!("{namespace}\\{class}ServiceProvider")],
                "aliases": {class: format!("{namespace}\\Facades\\{class}")},
            },
        },
        "minimum-stability": "dev",
        "prefer-stable": true,
    })
}

fn create(out: &Out, args: &CreateArgs) -> Result<bool, String> {
    let Some((vendor, package)) = args.vendor_package.split_once('/') else {
        out.error(&format!(
            "Expected vendor/package, got: {}",
            args.vendor_package
        ));
        return Ok(false);
    };
    let description = args.description.as_deref().unwrap_or("");
    let dry_run = args.dry_run;

    // Str::after: everything after the first `laravel-`, anywhere in the name.
    let config_file = package.split_once("laravel-").map_or(package, |(_, b)| b);

    let namespace = args
        .namespace
        .as_deref()
        .unwrap_or("")
        .trim_matches('\\')
        .to_string();
    let namespace = if truthy(&namespace) {
        namespace
    } else {
        root_namespace(&namespaces(), vendor, package)
    };
    let class = namespace.rsplit('\\').next().unwrap_or(&namespace);

    let author = or(args.author.as_deref(), || {
        let git = git_config("user.name");
        if truthy(&git) {
            git
        } else {
            "Jefferson Gonçalves".into()
        }
    });
    let email = or(args.email.as_deref(), || git_config("user.email"));
    let year = year().to_string();

    let dir = or(args.path.as_deref(), || {
        let cwd = std::env::current_dir().unwrap_or_default();
        format!("{}{}{package}", cwd.display(), std::path::MAIN_SEPARATOR)
    });

    let mut files: Vec<String> = Vec::new();
    let mut write = |relative: &str, content: &str| -> Result<(), String> {
        let path = format!("{dir}/{relative}");
        if Path::new(&path).exists() {
            files.push(format!("skip (exists) {relative}"));
            return Ok(());
        }
        if dry_run {
            files.push(format!("write (dry-run) {relative}"));
            return Ok(());
        }
        if let Some(parent) = Path::new(&path).parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{path}: {e}"))?;
        }
        std::fs::write(&path, content).map_err(|e| format!("{path}: {e}"))?;
        files.push(format!("write {relative}"));
        Ok(())
    };

    if !dry_run {
        for d in [
            "src/Commands",
            "src/Facades",
            "config",
            "database/migrations",
            "resources/lang/en",
            "resources/lang/pt_BR",
            "resources/views",
            "tests/Feature",
            "tests/Unit",
            "art",
            ".github/workflows",
        ] {
            let path = format!("{dir}/{d}");
            std::fs::create_dir_all(&path).map_err(|e| format!("{path}: {e}"))?;
        }
    }

    let composer = composer_json(
        vendor,
        package,
        description,
        list(args.keywords.as_deref()),
        args.require.as_deref(),
        &author,
        &email,
        &namespace,
        class,
    );
    let vars = [
        ("NAMESPACE", namespace.as_str()),
        ("CLASS", class),
        ("PACKAGE", package),
        ("VENDOR", vendor),
        ("DESCRIPTION", description),
        ("AUTHOR", author.as_str()),
        ("YEAR", year.as_str()),
    ];
    let stub = |template: &str| render(template, &vars);

    write("composer.json", &(php_json(&composer) + "\n"))?;
    write(".editorconfig", include_str!("../stubs/editorconfig"))?;
    write(".gitattributes", include_str!("../stubs/gitattributes"))?;
    write(".gitignore", include_str!("../stubs/gitignore"))?;
    write("LICENSE.md", &stub(include_str!("../stubs/LICENSE.md")))?;
    write("CHANGELOG.md", include_str!("../stubs/CHANGELOG.md"))?;
    write(
        "phpstan.neon.dist",
        include_str!("../stubs/phpstan.neon.dist"),
    )?;
    write(
        "phpunit.xml.dist",
        &stub(include_str!("../stubs/phpunit.xml.dist")),
    )?;
    write("README.md", &stub(include_str!("../stubs/README.md")))?;
    write(
        "tests/TestCase.php",
        &stub(include_str!("../stubs/TestCase.php")),
    )?;
    write("tests/Pest.php", &stub(include_str!("../stubs/Pest.php")))?;
    write(
        &format!("src/{class}ServiceProvider.php"),
        &stub(include_str!("../stubs/ServiceProvider.php")),
    )?;
    write(
        &format!("src/Facades/{class}.php"),
        &stub(include_str!("../stubs/Facade.php")),
    )?;
    write(
        &format!("config/{config_file}.php"),
        "<?php\n\nreturn [\n];\n",
    )?;
    write(
        ".github/workflows/tests.yml",
        include_str!("../stubs/tests.yml"),
    )?;
    write(
        ".github/workflows/pint.yml",
        include_str!("../stubs/pint.yml"),
    )?;
    write(
        ".github/workflows/phpstan.yml",
        include_str!("../stubs/phpstan.yml"),
    )?;
    write(
        ".github/workflows/update-changelog.yml",
        include_str!("../stubs/update-changelog.yml"),
    )?;
    write(
        ".github/workflows/dependabot-auto-merge.yml",
        include_str!("../stubs/dependabot-auto-merge.yml"),
    )?;

    let mut git_log = Vec::new();
    if !args.no_git {
        for (cmd, argv) in [
            ("init -q", &["init", "-q"][..]),
            ("checkout -q -B main", &["checkout", "-q", "-B", "main"]),
            ("add .", &["add", "."]),
            (
                "commit -q -m \"chore: scaffold package structure\"",
                &["commit", "-q", "-m", "chore: scaffold package structure"],
            ),
        ] {
            git_log.push(git(&dir, cmd, argv, dry_run)?);
        }
    }

    out.info(&format!(
        "{}Scaffolded {vendor}/{package} at {dir}",
        if dry_run { "[dry-run] " } else { "" }
    ));
    for line in &files {
        println!("  {line}");
    }
    if !args.no_git {
        println!("  git: {}", git_log.join(" | "));
    }
    println!();
    out.info("Next steps:");
    for step in [
        "composer install".to_string(),
        "vendor/bin/pest".into(),
        "vendor/bin/phpstan analyse".into(),
        "vendor/bin/pint".into(),
        format!("gh repo create {vendor}/{package} --public --source={dir} --remote=origin --push"),
    ] {
        println!("  - {step}");
    }
    Ok(true)
}

fn git(dir: &str, cmd: &str, argv: &[&str], dry_run: bool) -> Result<String, String> {
    if dry_run {
        return Ok(format!("(dry-run) git {cmd}"));
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    Ok(
        match std::process::Command::new("git")
            .args(argv)
            .current_dir(dir)
            .output()
        {
            Ok(o) if o.status.success() => format!("git {cmd} ok"),
            Ok(o) => format!(
                "git {cmd} FAILED: {}",
                php_trim(&String::from_utf8_lossy(&o.stderr))
            ),
            Err(e) => format!("git {cmd} FAILED: {e}"),
        },
    )
}

fn self_update(out: &Out, check: bool) -> bool {
    let current = env!("CARGO_PKG_VERSION");
    out.info(&format!("Current version: <comment>{current}</comment>"));

    let releases = match self_update::backends::github::Update::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name("laravel-package")
        .current_version(current)
        .build()
        .and_then(|u| u.get_latest_release())
    {
        Ok(r) => r,
        Err(e) => {
            out.error(&format!("Failed to fetch latest release from GitHub: {e}"));
            return false;
        }
    };
    let Some(release) = releases.latest() else {
        out.error("Invalid release data from GitHub.");
        return false;
    };
    let latest = release.version().trim_start_matches('v').to_string();

    if !self_update::version::bump_is_greater(current, &latest).unwrap_or(false) {
        out.info("You are already using the latest version.");
        return true;
    }
    out.info(&format!(
        "A new version is available: <comment>{latest}</comment>"
    ));
    if check {
        return true;
    }

    let target = self_update::get_target();
    let ext = if cfg!(windows) { "zip" } else { "tar.gz" };
    let asset_name = format!("{REPO_NAME}-{latest}-{target}.{ext}");
    let Some(asset) = release.assets().iter().find(|a| a.name() == asset_name) else {
        out.error(&format!(
            "Release asset {asset_name} not found in the latest release."
        ));
        return false;
    };

    let result = (|| -> Result<(), String> {
        let tmp = std::env::temp_dir().join(format!("laravel_package_{}", std::process::id()));
        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let archive = tmp.join(&asset_name);
        out.task("Downloading update", || {
            let mut file = std::fs::File::create(&archive).map_err(|e| e.to_string())?;
            self_update::Download::from_url(asset.download_url())
                .request_header("Accept", "application/octet-stream")
                .download_to(&mut file)
                .map_err(|e| format!("Failed to download the update: {e}"))
        })?;
        let bin = format!("laravel-package{}", std::env::consts::EXE_SUFFIX);
        let replaced = out.task("Replacing binary", || {
            self_update::Extract::from_source(&archive)
                .extract_file(&tmp, &bin)
                .map_err(|e| format!("Failed to extract the update: {e}"))?;
            self_replace::self_replace(tmp.join(&bin))
                .map_err(|e| format!("Failed to replace the binary: {e}"))
        });
        let _ = std::fs::remove_dir_all(&tmp);
        replaced
    })();

    if let Err(e) = result {
        out.error(&e);
        return false;
    }
    println!();
    out.info(&format!(
        "Successfully updated to <comment>{latest}</comment>."
    ));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studly_matches_php() {
        assert_eq!(studly("laravel-widget"), "LaravelWidget");
        assert_eq!(studly("foo_bar baz"), "FooBarBaz");
        assert_eq!(studly("posthog"), "Posthog");
        assert_eq!(studly(""), "");
    }

    #[test]
    fn root_namespace_drops_laravel_prefix_and_uses_the_map() {
        let empty = Map::new();
        assert_eq!(
            root_namespace(&empty, "acme", "laravel-widget"),
            "Acme\\Widget"
        );
        assert_eq!(root_namespace(&empty, "acme", "laravel-"), "Acme\\Package");
        let mut map = Map::new();
        map.insert("posthog".into(), "PostHog".into());
        assert_eq!(root_namespace(&map, "x", "laravel-PostHog"), "X\\PostHog");
    }

    #[test]
    fn render_is_single_pass() {
        let vars = [("A", "{B}"), ("B", "b")];
        assert_eq!(render("{A}-{B}-{C}-${{ x }}", &vars), "{B}-b-{C}-${{ x }}");
    }

    #[test]
    fn json_escapes_like_php() {
        let v = json!({"d": "a/\"b\"\\ é\u{2028}"});
        assert_eq!(
            php_json(&v),
            "{\n    \"d\": \"a/\\\"b\\\"\\\\ é\\u2028\"\n}"
        );
        assert_eq!(php_json(&json!({"k": []})), "{\n    \"k\": []\n}");
    }

    #[test]
    fn year_is_sane() {
        assert!(year() >= 2026);
    }
}
