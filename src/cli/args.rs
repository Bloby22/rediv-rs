//! Command-line argument types and parsing.
//!
//! Parsing is hand-written on purpose: the CLI has no argument-parsing
//! dependency, every flag is validated here, and unknown flags are an
//! error with a hint instead of being silently ignored.

use std::path::PathBuf;

/// Options shared by the commands that start a local server (`dev`,
/// `serve` and its `preview` alias).
///
/// `host` and `port` stay optional so `rediv.toml` can provide defaults
/// and command-line flags can override them; see
/// [`ServeOptions::resolve`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServeOptions {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub open: bool,
    pub live_reload: bool,
}

impl Default for ServeOptions {
    fn default() -> Self {
        Self {
            host: None,
            port: None,
            open: false,
            live_reload: true,
        }
    }
}

impl ServeOptions {
    /// Fill unset host/port from project config, then from the built-in
    /// defaults (`127.0.0.1:8080`).
    pub fn resolve(&self, config: Option<&crate::cli::config::Config>) -> (String, u16) {
        let host = self
            .host
            .clone()
            .or_else(|| config.and_then(|config| config.host.clone()))
            .unwrap_or_else(|| "127.0.0.1".to_owned());
        let port = self
            .port
            .or_else(|| config.and_then(|config| config.port))
            .unwrap_or(8080);
        (host, port)
    }
}

/// Options for `rediv build`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildOptions {
    /// Project directory. `None` means discover it from the current
    /// directory, like the other project commands.
    pub path: Option<PathBuf>,
    /// Cargo package to build inside a workspace.
    pub package: Option<String>,
    /// Cargo features forwarded to `cargo build --features`.
    pub features: Option<String>,
    /// Output directory, relative to the project root unless absolute.
    pub out_dir: Option<PathBuf>,
    /// Production profile by default; `--debug` selects Cargo's dev profile.
    pub release: bool,
    /// Replace the output directory instead of merging into it.
    pub clean: bool,
    /// Run `wasm-opt -Oz` on the generated WebAssembly when requested.
    pub wasm_opt: bool,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            path: None,
            package: None,
            features: None,
            out_dir: None,
            release: true,
            clean: true,
            wasm_opt: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help {
        topic: Option<String>,
    },
    Version,
    Init {
        path: PathBuf,
        template: String,
    },
    Build {
        options: BuildOptions,
    },
    Dev {
        options: ServeOptions,
        no_build: bool,
    },
    Serve {
        path: Option<PathBuf>,
        options: ServeOptions,
        watch: bool,
        preview: bool,
    },
    Check,
    Fmt,
    Clean,
    Doctor,
    Tauri {
        action: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub command: Command,
}

fn parse_port(value: &str) -> crate::error::Result<u16> {
    value.parse::<u16>().map_err(|_| {
        crate::error::Error::new(format!(
            "invalid port: {value} (expected a number between 0 and 65535)"
        ))
    })
}

/// Parse the flags accepted by `dev` / `serve` / `preview`.
///
/// Returns the remaining positional arguments so `serve` can take an
/// optional directory.
fn parse_serve_flags(
    arguments: &mut impl Iterator<Item = String>,
    command: &str,
) -> crate::error::Result<(ServeOptions, Vec<String>, bool, bool)> {
    let mut options = ServeOptions::default();
    let mut positional = Vec::new();
    let mut watch = false;
    let mut no_build = false;
    while let Some(argument) = arguments.next() {
        // Support both `--port 3000` and `--port=3000`.
        let (flag, inline_value) = match argument.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => {
                (flag.to_owned(), Some(value.to_owned()))
            }
            _ => (argument.clone(), None),
        };
        let mut take_value = |name: &str| -> crate::error::Result<String> {
            inline_value
                .clone()
                .or_else(|| arguments.next())
                .ok_or_else(|| {
                    crate::error::Error::new(format!(
                        "{name} needs a value; see `rediv help {command}`"
                    ))
                })
        };
        match flag.as_str() {
            "--port" | "-p" => options.port = Some(parse_port(&take_value("--port")?)?),
            "--host" => options.host = Some(take_value("--host")?),
            "--open" => options.open = true,
            "--no-reload" => options.live_reload = false,
            "--watch" => watch = true,
            "--no-watch" => watch = false,
            "--no-build" if command == "dev" => no_build = true,
            "-h" | "--help" => positional.push("--help".to_owned()),
            _ if flag.starts_with('-') => {
                return Err(crate::error::Error::new(format!(
                    "unknown flag for `rediv {command}`: {flag}; see `rediv help {command}`"
                )));
            }
            _ => positional.push(argument),
        }
    }
    Ok((options, positional, watch, no_build))
}

fn parse_build_flags(
    arguments: &mut impl Iterator<Item = String>,
) -> crate::error::Result<BuildOptions> {
    let mut options = BuildOptions::default();
    while let Some(argument) = arguments.next() {
        let (flag, inline_value) = match argument.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => {
                (flag.to_owned(), Some(value.to_owned()))
            }
            _ => (argument.clone(), None),
        };
        let mut take_value = |name: &str| -> crate::error::Result<String> {
            inline_value
                .clone()
                .or_else(|| arguments.next())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    crate::error::Error::new(format!(
                        "{name} needs a value; see `rediv help build`"
                    ))
                })
        };
        match flag.as_str() {
            "--release" => options.release = true,
            "--debug" => options.release = false,
            "--clean" => options.clean = true,
            "--no-clean" => options.clean = false,
            "--wasm-opt" => options.wasm_opt = true,
            "--out-dir" | "-o" => options.out_dir = Some(PathBuf::from(take_value("--out-dir")?)),
            "--package" | "-p" => options.package = Some(take_value("--package")?),
            "--features" => options.features = Some(take_value("--features")?),
            "-h" | "--help" => {
                return Err(crate::error::Error::new("__rediv_help_build__"));
            }
            _ if flag.starts_with('-') => {
                return Err(crate::error::Error::new(format!(
                    "unknown flag for `rediv build`: {flag}; see `rediv help build`"
                )));
            }
            _ if options.path.is_none() => options.path = Some(PathBuf::from(argument)),
            _ => {
                return Err(crate::error::Error::new(format!(
                    "unexpected argument for `rediv build`: {argument}; see `rediv help build`"
                )));
            }
        }
    }
    Ok(options)
}

impl Args {
    pub fn parse_from<I, S>(arguments: I) -> crate::error::Result<Self>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut arguments = arguments.into_iter().map(Into::into);
        let _program = arguments.next();
        let command = match arguments.next().as_deref() {
            None | Some("help") | Some("-h") | Some("--help") => Command::Help {
                topic: arguments.next(),
            },
            Some("version") | Some("-V") | Some("--version") => Command::Version,
            Some("init") | Some("new") => {
                let mut path = PathBuf::from(".");
                let mut template = "web".to_owned();
                while let Some(argument) = arguments.next() {
                    match argument.as_str() {
                        "--template" | "-t" => {
                            template = arguments.next().ok_or_else(|| {
                                crate::error::Error::new("--template needs a value")
                            })?;
                        }
                        _ if argument.starts_with("--template=") => {
                            template = argument["--template=".len()..].to_owned();
                        }
                        _ if argument.starts_with('-') => {
                            return Err(crate::error::Error::new(format!(
                                "unknown flag for `rediv init`: {argument}; see `rediv help init`"
                            )));
                        }
                        _ => path = PathBuf::from(argument),
                    }
                }
                Command::Init { path, template }
            }
            Some("build") => match parse_build_flags(&mut arguments) {
                Ok(options) => Command::Build { options },
                Err(error) if error.message == "__rediv_help_build__" => Command::Help {
                    topic: Some("build".to_owned()),
                },
                Err(error) => return Err(error),
            },
            Some("dev") | Some("start") => {
                let (options, positional, _watch, no_build) =
                    parse_serve_flags(&mut arguments, "dev")?;
                if positional.iter().any(|item| item == "--help") {
                    Command::Help {
                        topic: Some("dev".to_owned()),
                    }
                } else if let Some(extra) = positional.first() {
                    return Err(crate::error::Error::new(format!(
                        "unexpected argument for `rediv dev`: {extra}"
                    )));
                } else {
                    Command::Dev { options, no_build }
                }
            }
            Some(name @ ("serve" | "preview")) => {
                let preview = name == "preview";
                let (options, positional, watch_flag, _no_build) =
                    parse_serve_flags(&mut arguments, name)?;
                if positional.iter().any(|item| item == "--help") {
                    Command::Help {
                        topic: Some(name.to_owned()),
                    }
                } else if positional.len() > 1 {
                    return Err(crate::error::Error::new(format!(
                        "unexpected argument for `rediv {name}`: {}",
                        positional[1]
                    )));
                } else {
                    // `serve` is the live server: it watches by default.
                    // `preview` serves a finished build as-is unless
                    // `--watch` is given. `--no-reload` disables both
                    // injection and watching.
                    let watch = options.live_reload && (watch_flag || !preview);
                    Command::Serve {
                        path: positional.into_iter().next().map(PathBuf::from),
                        options,
                        watch,
                        preview,
                    }
                }
            }
            Some("check") => Command::Check,
            Some("fmt") => Command::Fmt,
            Some("clean") => Command::Clean,
            Some("doctor") => Command::Doctor,
            Some("tauri") => Command::Tauri {
                action: arguments.next().unwrap_or_else(|| "dev".to_owned()),
            },
            Some(other) => {
                return Err(crate::error::Error::new(format!(
                    "unknown command: {other}; run `rediv help`"
                )));
            }
        };
        Ok(Self { command })
    }
}

/// Help text for `rediv help [command]`.
pub fn help_text(topic: Option<&str>) -> String {
    match topic {
        Some("dev") => "rediv dev [--host <host>] [--port <port>] [--open] [--no-build] [--no-reload]\n\nBuild the project, serve dist/ and live-reload the browser.\nSource files are watched; every change rebuilds and reloads.\nA failed rebuild shows an error overlay instead of reloading.\n\n  --host <host>   interface to bind (default 127.0.0.1, or rediv.toml)\n  --port, -p <n>  port to bind (default 8080, or rediv.toml; 0 = free port)\n  --open          open the page in the default browser\n  --no-build      serve the existing dist/ without building first\n  --no-reload     do not inject the live-reload client or watch files\n"
            .to_owned(),
        Some("serve") | Some("preview") => {
            let name = topic.unwrap_or("serve");
            format!(
                "rediv {name} [directory] [--host <host>] [--port <port>] [--open] [--watch] [--no-reload]\n\nServe a directory as static files with SPA fallback, without building.\nWithout a directory it serves the project dist/ (or the current\nfolder when it contains index.html).\n\n`serve` watches the directory and live-reloads on change;\n`preview` serves a finished build as-is unless --watch is given.\n\n  --host <host>   interface to bind (default 127.0.0.1, or rediv.toml)\n  --port, -p <n>  port to bind (default 8080, or rediv.toml; 0 = free port)\n  --open          open the page in the default browser\n  --watch         watch files and live-reload (default for `serve`)\n  --no-watch      do not watch files\n  --no-reload     do not inject the live-reload client or watch files\n"
            )
        }
        Some("init") => "rediv init [path] [--template <name>]\n\nScaffold a new Rediv project (defaults to the current directory).\nTemplates: web, web-router, tauri, minimal.\n"
            .to_owned(),
        Some("build") => "rediv build [path] [--release|--debug] [--out-dir <directory>]\n            [--package <name>] [--features <features>] [--wasm-opt] [--no-clean]\n\nBuild the project into dist/ (or --out-dir): Cargo compiles the\nWebAssembly, wasm-bindgen generates dist/pkg/, the project index.html\n(or public/index.html) is copied and pointed at that bundle, and\npublic/ assets are copied alongside it. Without an index.html a\nminimal one is generated. The output directory is replaced only\nafter a successful build, so a failed build keeps the old dist/.\n\n  [path]              project directory (default: discover from here)\n  --release           production build (default)\n  --debug             faster development build\n  --out-dir, -o <dir> output directory (default dist, or rediv.toml)\n  --package, -p <name> Cargo package to build in a workspace\n  --features <list>   Cargo features to enable\n  --wasm-opt          optimize the .wasm with wasm-opt -Oz\n  --no-clean          merge into the output directory instead of replacing it\n\nExamples:\n  rediv build\n  rediv build examples/vj-scut --out-dir dist --wasm-opt\n  rediv build --debug -o preview\n".to_owned(),
        Some(other) => format!("unknown help topic: {other}\n\n{}", help_text(None)),
        None => "Rediv — Rust + JSX-like .rsx for the web\n\nUsage: rediv <command> [options]\n\nCommands:\n  init [path]       scaffold a new project (alias: new)\n  dev               build, serve dist/ and live-reload on change (alias: start)\n  serve [directory] live server for a directory, no build, reloads on change\n  preview [dir]     serve a finished build as-is (add --watch to reload)\n  build [path]      build into dist/ (see `rediv help build`)\n  check             type-check the project without producing a bundle\n  fmt               run cargo fmt --all\n  clean             remove generated build output (dist/, .rediv/)\n  doctor            check the local toolchain and report problems\n  tauri [action]    forward to the Tauri workflow (dev or build)\n  version           print the rediv version\n  help [command]    show this help, or help for one command\n\nServer flags (dev / serve / preview): --host, --port/-p, --open,\n--no-reload; `dev` also takes --no-build. Host and port can also be\nset in rediv.toml. Run `rediv help dev` or `rediv help serve` for details.\n"
            .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Args, Command};

    #[test]
    fn parses_tauri_subcommands() {
        let args = Args::parse_from(["rediv", "tauri", "build"]).expect("valid command");
        assert!(matches!(
            args.command,
            Command::Tauri { action } if action == "build"
        ));
    }

    #[test]
    fn rejects_unknown_commands_and_flags() {
        assert!(Args::parse_from(["rediv", "unknown"]).is_err());
        assert!(Args::parse_from(["rediv", "dev", "--bogus"]).is_err());
        assert!(Args::parse_from(["rediv", "serve", "--port", "nope"]).is_err());
        assert!(Args::parse_from(["rediv", "serve", "--port"]).is_err());
    }

    #[test]
    fn bare_invocation_and_help_flags_show_help() {
        for argv in [
            vec!["rediv"],
            vec!["rediv", "--help"],
            vec!["rediv", "help"],
        ] {
            let args = Args::parse_from(argv).expect("help");
            assert!(matches!(args.command, Command::Help { topic: None }));
        }
        let args = Args::parse_from(["rediv", "dev", "--help"]).expect("dev help");
        assert!(matches!(
            args.command,
            Command::Help { topic: Some(topic) } if topic == "dev"
        ));
        let args = Args::parse_from(["rediv", "--version"]).expect("version");
        assert!(matches!(args.command, Command::Version));
    }

    #[test]
    fn parses_dev_server_flags() {
        let args = Args::parse_from([
            "rediv",
            "dev",
            "--port=3000",
            "-p",
            "3001",
            "--host",
            "0.0.0.0",
            "--open",
            "--no-build",
        ])
        .expect("dev flags");
        match args.command {
            Command::Dev { options, no_build } => {
                assert_eq!(options.port, Some(3001));
                assert_eq!(options.host.as_deref(), Some("0.0.0.0"));
                assert!(options.open);
                assert!(options.live_reload);
                assert!(no_build);
            }
            other => panic!("expected dev, got {other:?}"),
        }
    }

    #[test]
    fn serve_watches_by_default_preview_does_not() {
        let args = Args::parse_from(["rediv", "serve", "examples/vj-scut", "--port", "8000"])
            .expect("serve");
        match args.command {
            Command::Serve {
                path,
                options,
                watch,
                preview,
            } => {
                assert_eq!(
                    path.as_deref(),
                    Some(std::path::Path::new("examples/vj-scut"))
                );
                assert_eq!(options.port, Some(8000));
                assert!(watch);
                assert!(!preview);
            }
            other => panic!("expected serve, got {other:?}"),
        }
        let args = Args::parse_from(["rediv", "preview"]).expect("preview");
        assert!(matches!(
            args.command,
            Command::Serve {
                watch: false,
                preview: true,
                ..
            }
        ));
        let args = Args::parse_from(["rediv", "serve", "--no-reload"]).expect("no reload");
        assert!(matches!(
            args.command,
            Command::Serve {
                watch: false,
                options,
                ..
            } if !options.live_reload
        ));
    }

    #[test]
    fn parses_build_options_and_rejects_unknown_flags() {
        let args = Args::parse_from([
            "rediv",
            "build",
            "examples/vj-scut",
            "--debug",
            "--out-dir=public-dist",
            "-p",
            "vj-scut-portfolio",
            "--features",
            "web",
            "--wasm-opt",
            "--no-clean",
        ])
        .expect("build options");
        match args.command {
            Command::Build { options } => {
                assert_eq!(
                    options.path.as_deref(),
                    Some(std::path::Path::new("examples/vj-scut"))
                );
                assert!(!options.release);
                assert_eq!(
                    options.out_dir.as_deref(),
                    Some(std::path::Path::new("public-dist"))
                );
                assert_eq!(options.package.as_deref(), Some("vj-scut-portfolio"));
                assert_eq!(options.features.as_deref(), Some("web"));
                assert!(options.wasm_opt);
                assert!(!options.clean);
            }
            other => panic!("expected build, got {other:?}"),
        }
        assert!(Args::parse_from(["rediv", "build", "--bogus"]).is_err());
        assert!(Args::parse_from(["rediv", "build", "one", "two"]).is_err());
        let args = Args::parse_from(["rediv", "build", "--help"]).expect("build help");
        assert!(matches!(args.command, Command::Help { topic: Some(topic) } if topic == "build"));
    }

    #[test]
    fn init_takes_a_template() {
        let args =
            Args::parse_from(["rediv", "init", "my-app", "--template", "minimal"]).expect("init");
        assert!(matches!(
            args.command,
            Command::Init { template, .. } if template == "minimal"
        ));
    }
}
