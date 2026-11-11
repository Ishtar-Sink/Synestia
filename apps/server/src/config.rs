//! Configuração da instância, lida das variáveis `SYNESTIA_`, com padrões seguros.

use std::net::SocketAddr;
use std::path::PathBuf;

use ipnet::IpNet;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("variável obrigatória ausente: {0}")]
    Missing(&'static str),
    #[error("valor inválido em {name}: {reason}")]
    Invalid { name: &'static str, reason: String },
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    pub public_url: String,
    pub trusted_proxies: Vec<IpNet>,
    pub session_idle_minutes: u32,
    pub data_dir: PathBuf,
    pub encryption_key_file: PathBuf,
    pub log_level: String,
    pub source_url: String,
    pub web_dir: PathBuf,
}

impl Config {
    /// Lê a configuração das variáveis de ambiente do processo.
    ///
    /// # Errors
    ///
    /// Devolve [`ConfigError`] quando falta uma variável obrigatória ou um valor é inválido.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Lê a configuração de uma função de consulta, para testar sem mexer no ambiente.
    ///
    /// # Errors
    ///
    /// Devolve [`ConfigError`] quando falta uma variável obrigatória ou um valor é inválido.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |name: &str, default: &str| lookup(name).unwrap_or_else(|| default.to_owned());

        let database_url =
            lookup("SYNESTIA_DATABASE_URL").ok_or(ConfigError::Missing("SYNESTIA_DATABASE_URL"))?;

        let bind_addr = get("SYNESTIA_BIND_ADDR", "127.0.0.1:8080")
            .parse()
            .map_err(|e: std::net::AddrParseError| ConfigError::Invalid {
                name: "SYNESTIA_BIND_ADDR",
                reason: e.to_string(),
            })?;

        let trusted_proxies = get("SYNESTIA_TRUSTED_PROXIES", "")
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| {
                s.parse::<IpNet>()
                    .or_else(|_| s.parse::<std::net::IpAddr>().map(IpNet::from))
                    .map_err(|_| ConfigError::Invalid {
                        name: "SYNESTIA_TRUSTED_PROXIES",
                        reason: format!("endereço ou rede inválida: {s}"),
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;

        let session_idle_minutes = get("SYNESTIA_SESSION_IDLE_MINUTES", "5").parse().map_err(
            |e: std::num::ParseIntError| ConfigError::Invalid {
                name: "SYNESTIA_SESSION_IDLE_MINUTES",
                reason: e.to_string(),
            },
        )?;

        Ok(Self {
            database_url,
            bind_addr,
            public_url: get("SYNESTIA_PUBLIC_URL", "http://localhost:8080"),
            trusted_proxies,
            session_idle_minutes,
            data_dir: get("SYNESTIA_DATA_DIR", "/var/lib/synestia").into(),
            encryption_key_file: get("SYNESTIA_ENCRYPTION_KEY_FILE", "/run/secrets/synestia_key")
                .into(),
            log_level: get("SYNESTIA_LOG_LEVEL", "info"),
            source_url: get(
                "SYNESTIA_SOURCE_URL",
                "https://github.com/Ishtar-Sink/Synestia",
            ),
            web_dir: get("SYNESTIA_WEB_DIR", "/usr/share/synestia/web").into(),
        })
    }

    /// Indica se a instância é servida por HTTPS.
    #[must_use]
    pub fn uses_tls(&self) -> bool {
        self.public_url.starts_with("https://")
    }

    /// A origem pública, sem barra final, comparada com o cabeçalho `Origin`.
    #[must_use]
    pub fn public_origin(&self) -> &str {
        self.public_url.trim_end_matches('/')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        }
    }

    #[test]
    fn defaults_are_safe() {
        let config = Config::from_lookup(lookup(&[("SYNESTIA_DATABASE_URL", "postgres://x")]))
            .expect("config válida");
        assert_eq!(config.bind_addr.to_string(), "127.0.0.1:8080");
        assert!(config.trusted_proxies.is_empty());
        assert_eq!(config.session_idle_minutes, 5);
        assert!(!config.uses_tls());
        assert_eq!(config.public_origin(), "http://localhost:8080");
    }

    #[test]
    fn database_url_is_required() {
        let error = Config::from_lookup(lookup(&[])).expect_err("deve faltar o banco");
        assert_eq!(error, ConfigError::Missing("SYNESTIA_DATABASE_URL"));
    }

    #[test]
    fn rejects_invalid_trusted_proxy() {
        let error = Config::from_lookup(lookup(&[
            ("SYNESTIA_DATABASE_URL", "postgres://x"),
            ("SYNESTIA_TRUSTED_PROXIES", "172.30.0.1, nao-e-ip"),
        ]))
        .expect_err("proxy inválido");
        assert!(matches!(
            error,
            ConfigError::Invalid {
                name: "SYNESTIA_TRUSTED_PROXIES",
                ..
            }
        ));
    }
}
