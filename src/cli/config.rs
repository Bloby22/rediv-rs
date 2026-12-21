//! Project configuration data and loading entry point.

use std::path::Path;

use crate::error::Result;

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub name: String,
    pub entry: String,
    /// Default live-server host (`host = "127.0.0.1"`).
    pub host: Option<String>,
    /// Default live-server port (`port = 8080`).
    pub port: Option<u16>,
    /// Default build output (`out_dir = "dist"`).
    pub out_dir: Option<String>,
}

pub fn load(path: &Path) -> Result<Config> {
    let contents = std::fs::read_to_string(path)?;
    let mut config = Config::default();
    for (line_number, line) in contents.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or_else(|| {
            crate::error::Error::new(format!("invalid config at line {}", line_number + 1))
        })?;
        let value = value.trim().trim_matches('"').trim_matches('\'').to_owned();
        match key.trim() {
            "name" => config.name = value,
            "entry" => config.entry = value,
            "host" => config.host = Some(value),
            "out_dir" | "out-dir" => config.out_dir = Some(value),
            "port" => {
                config.port = Some(value.parse().map_err(|_| {
                    crate::error::Error::new(format!(
                        "invalid port in config at line {}",
                        line_number + 1
                    ))
                })?);
            }
            _ => {}
        }
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::load;

    #[test]
    fn loads_name_and_entry_from_config() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("rediv-config-{unique}.toml"));
        std::fs::write(
            &path,
            "name = \"demo\"\nentry = 'src/main.rsx' # entry\nhost = \"0.0.0.0\"\nport = 3000\nout_dir = \"public-dist\"\n",
        )
        .expect("write fixture");

        let config = load(&path).expect("valid config");
        std::fs::remove_file(path).expect("remove fixture");

        assert_eq!(config.name, "demo");
        assert_eq!(config.entry, "src/main.rsx");
        assert_eq!(config.host.as_deref(), Some("0.0.0.0"));
        assert_eq!(config.port, Some(3000));
        assert_eq!(config.out_dir.as_deref(), Some("public-dist"));
    }

    #[test]
    fn rejects_malformed_config_lines() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("rediv-config-{unique}.toml"));
        std::fs::write(&path, "not a key-value pair\n").expect("write fixture");

        let result = load(&path);
        std::fs::remove_file(path).expect("remove fixture");

        assert!(result.is_err());
    }
}
