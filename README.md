![laravel-package-rust](banners/laravel-package-rust.png)

# laravel-package-rust

Scaffold new open-source Laravel packages with git already configured. `laravel-package create vendor/package` writes the mechanical, repeatable part of a Spatie-style package (skeleton, `composer.json`, Service Provider and Facade stubs, CI workflows) and makes the first commit on `main`. Fully non-interactive: every input is an argument or a flag, so an AI agent or a script can drive it as easily as a human.

```console
> laravel-package create jeffersongoncalves/laravel-cep "Brazilian CEP lookup for Laravel" --no-git

   INFO  Scaffolded jeffersongoncalves/laravel-cep at D:\code\laravel-cep.

  write composer.json
  write .editorconfig
  ...
  write src/CepServiceProvider.php
  write src/Facades/Cep.php
  write config/cep.php
  write .github/workflows/tests.yml
  ...
```

It replaces [laravel-package-cli](https://github.com/jeffersongoncalves/laravel-package-cli), the PHP version: same `laravel-package` command, byte-identical generated files, no PHP runtime needed to run it.

## Install

**Scoop**

```console
scoop bucket add laravel-package-rust https://github.com/jeffersongoncalves/laravel-package-rust
scoop install laravel-package-rust
```

**winget**

```console
winget install JeffersonGoncalves.LaravelPackageRust
```

**Cargo**

```console
cargo install jeffersongoncalves-laravel-package-rust
```

**Download**: grab the archive for your machine from [Releases](https://github.com/jeffersongoncalves/laravel-package-rust/releases) (`x86_64-pc-windows-msvc` for most PCs, `aarch64-pc-windows-msvc` for ARM) and put `laravel-package.exe` in a folder on your `PATH`. Linux (static musl) and macOS builds are there too.

Coming from laravel-package-cli? Run `composer global remove jeffersongoncalves/laravel-package-cli` first so the two `laravel-package` commands don't clash.

Git is required for the first commit (skip it with `--no-git`).

## Commands

### `create`: scaffold a package

```console
laravel-package create vendor/package [description] [options]
```

| Argument | Required | |
|----------|----------|--|
| `vendor-package` | yes | `vendor/package`, e.g. `jeffersongoncalves/laravel-cep` |
| `description` | no | one-line description for `composer.json` and `README.md` (default empty) |

| Option | |
|--------|--|
| `--path=DIR` | target directory (default `./<package>` under the current directory) |
| `--namespace=NS` | PSR-4 root namespace, e.g. `"JeffersonGoncalves\PostHog"`; its last segment names the Service Provider, Facade and README title |
| `--keywords=LIST` | comma-separated `composer.json` keywords (default `laravel,<package>`) |
| `--require=LIST` | extra runtime deps, comma-separated `name:constraint` (constraint defaults to `*`); any `illuminate/*` entry drops the default `illuminate/contracts` |
| `--author="Name"` | default `git config user.name`, then `Jefferson Gonçalves` |
| `--email=EMAIL` | default `git config user.email` |
| `--no-git` | skip `git init` and the first commit |
| `--dry-run` | print the planned file list, write nothing |

Files that already exist are never overwritten (`skip (exists)`).

What gets written: `src/`, `config/`, `database/migrations/`, `resources/lang/{en,pt_BR}/`, `resources/views/`, `tests/{Feature,Unit}/`, `art/`; `composer.json` (spatie/laravel-package-tools, Pest, Larastan, Pint, Testbench), Service Provider and Facade stubs, `tests/TestCase.php` + `tests/Pest.php`, `phpstan.neon.dist`, `phpunit.xml.dist`, `.editorconfig`, `.gitattributes`, `.gitignore`, `LICENSE.md`, `CHANGELOG.md`, `README.md`, and the `tests`, `pint`, `phpstan`, `update-changelog` and `dependabot-auto-merge` workflows.

### `self-update`: update the binary

```console
laravel-package self-update           # download the latest release and replace laravel-package
laravel-package self-update --check   # only check
```

If you installed with Scoop, winget or Cargo, update through them instead so they keep track of the version.

## Namespace

The `laravel-` prefix is dropped, mirroring spatie/laravel-package-tools' `shortName()`, which also names the published config file:

| Package | Namespace | Classes | Config |
|---------|-----------|---------|--------|
| `acme/laravel-widget` | `Acme\Widget` | `WidgetServiceProvider`, `Facades\Widget` | `config/widget.php` |
| `jeffersongoncalves/laravel-cep` | `Jeffersongoncalves\Cep` | `CepServiceProvider`, `Facades\Cep` | `config/cep.php` |

Studly-casing can't see word boundaries inside one lowercase word (`posthog` becomes `Posthog`). Teach it once in `~/.package/vendornamespace.json` (override the location with `PACKAGE_NAMESPACES_FILE`), the same file filament-plugin-cli reads:

```json
{
    "jeffersongoncalves": "JeffersonGoncalves",
    "posthog": "PostHog"
}
```

Lookups are per whole slug and case-insensitive; unlisted slugs fall back to studly. `--namespace` still wins for one-offs.

## Exit codes

| Code | |
|------|--|
| 0 | success |
| 1 | `vendor-package` without a `/`, a write error, a self-update failure, or a usage error |

Colours are on in a terminal; `NO_COLOR=1` turns them off.

## Development

```console
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release      # target/release/laravel-package(.exe)
```

`tests/fixtures/` holds packages generated by the PHP laravel-package-cli 1.2.1; the tests check the Rust output against them byte for byte. Templates live in `stubs/` and are embedded in the binary.

Releases: bump `version` in `Cargo.toml`, commit, then push a tag with the same version (`git tag 0.2.0 && git push origin 0.2.0`). The workflow builds every target, publishes the release with all archives, and updates the Scoop manifest.

## License

MIT. See [LICENSE.md](LICENSE.md).
