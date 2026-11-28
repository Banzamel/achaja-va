//! An IMAP connection of one account (SSL or STARTTLS, optionally without certificate checks for
//! a self-signed home server) and the folder operations of the mail code: server folder names,
//! special folders, moving, deleting and finding a message again by its Message-ID.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use async_imap::types::Fetch;
use futures_util::TryStreamExt;
use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;

use super::accounts::Account;
use super::utf7;
use crate::error::{AppError, Result};
use crate::retry::Fail;

pub trait Stream: AsyncRead + AsyncWrite + Unpin + Send + std::fmt::Debug {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send + std::fmt::Debug> Stream for T {}
pub type Session = async_imap::Session<Box<dyn Stream>>;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// How often an IDLE wait looks at `wake()`.
const IDLE_CHECK: Duration = Duration::from_secs(30);

pub fn err(e: impl std::fmt::Display) -> AppError {
    AppError::Mail(e.to_string())
}

pub fn tls_config(verify: bool) -> Arc<rustls::ClientConfig> {
    crate::runtime::install_tls();
    if !verify {
        return crate::cast::insecure_config();
    }
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    Arc::new(
        rustls::ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth(),
    )
}

async fn tls(host: &str, verify: bool, tcp: TcpStream) -> Result<tokio_rustls::client::TlsStream<TcpStream>> {
    let name = ServerName::try_from(host.to_string()).map_err(err)?;
    tokio_rustls::TlsConnector::from(tls_config(verify))
        .connect(name, tcp)
        .await
        .map_err(err)
}

pub struct Imap {
    pub session: Session,
    pub caps: HashSet<String>,
    /// (personal prefix, separator), asked for once per connection.
    known_namespace: Option<(String, String)>,
}

pub async fn connect(account: &Account) -> Result<Imap> {
    let (host, verify) = (account.host(), account.flag("verify_tls", true));
    // connecting is tried again (a waking server, a dropped Wi-Fi); a refused login is not
    let host_name = host.as_str();
    let tcp = crate::retry::run(&crate::retry::NETWORK, move || async move {
        let connect = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect((host_name, account.port()))).await;
        connect
            .map_err(|_| Fail::Transient(err(format!("{host_name}: timeout"))))?
            .map_err(|e| Fail::Transient(err(e)))
    })
    .await?;
    let stream: Box<dyn Stream> = if account.security() == "ssl" {
        let mut client = async_imap::Client::new(tls(&host, verify, tcp).await?);
        client.read_response().await.map_err(err)?; // greeting
        Box::new(client.into_inner())
    } else {
        let mut client = async_imap::Client::new(tcp);
        client.read_response().await.map_err(err)?;
        if account.security() == "starttls" {
            client.run_command_and_check_ok("STARTTLS", None).await.map_err(err)?;
            Box::new(tls(&host, verify, client.into_inner()).await?)
        } else {
            Box::new(client.into_inner())
        }
    };
    let client = async_imap::Client::new(stream);
    let mut session = client
        .login(account.user(), account.text("password"))
        .await
        .map_err(|(e, _)| err(format!("login: {e}")))?;
    let caps = session
        .capabilities()
        .await
        .map_err(err)?
        .iter()
        .map(|capability| format!("{capability:?}").to_uppercase())
        .collect();
    Ok(Imap {
        session,
        caps,
        known_namespace: None,
    })
}

pub fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

impl Imap {
    pub fn has(&self, cap: &str) -> bool {
        self.caps.iter().any(|x| x.contains(cap))
    }

    async fn namespace(&mut self) -> (String, String) {
        if let Some(known) = &self.known_namespace {
            return known.clone();
        }
        let mut found = (String::new(), "/".to_string());
        if let Ok(mut names) = self.session.list(Some(""), Some("\"\"")).await {
            if let Ok(Some(root)) = names.try_next().await {
                found.1 = root.delimiter().unwrap_or("/").to_string();
            }
        }
        if let Ok(id) = self.session.run_command("NAMESPACE").await {
            let pattern = regex::Regex::new(r#"^\* NAMESPACE \(\("([^"]*)" (?:"([^"]*)"|NIL)\)"#).ok();
            while let Ok(Some(response)) = self.session.read_response().await {
                let raw = String::from_utf8_lossy(response.borrow_owner()).to_string();
                if let Some(groups) = pattern.as_ref().and_then(|x| x.captures(&raw)) {
                    let delimiter = groups.get(2).map_or(found.1.clone(), |x| x.as_str().to_string());
                    found = (groups[1].to_string(), delimiter);
                }
                if response.request_id() == Some(&id) {
                    break;
                }
            }
        }
        self.known_namespace = Some(found.clone());
        found
    }

    /// "Achaja/Reklamy" -> the server's form (separator, personal prefix, UTF-7).
    pub async fn server_folder(&mut self, name: &str) -> String {
        if name.eq_ignore_ascii_case("INBOX") {
            return "INBOX".into();
        }
        let (prefix, delim) = self.namespace().await;
        let path = utf7::encode(&name.replace('/', &delim));
        if prefix.is_empty() || path.starts_with(&prefix) {
            path
        } else {
            format!("{prefix}{path}")
        }
    }

    pub async fn folders(&mut self) -> Result<Vec<(String, String)>> {
        let names: Vec<_> = self
            .session
            .list(Some(""), Some("\"*\""))
            .await
            .map_err(err)?
            .try_collect()
            .await
            .map_err(err)?;
        Ok(names
            .iter()
            .map(|folder| {
                let attributes: Vec<String> = folder.attributes().iter().map(|x| format!("{x:?}")).collect();
                (folder.name().to_string(), attributes.join(" "))
            })
            .collect())
    }

    pub async fn exists(&mut self, folder: &str) -> bool {
        match self.session.list(Some(""), Some(&quote(folder))).await {
            Ok(stream) => stream
                .try_collect::<Vec<_>>()
                .await
                .map(|found| !found.is_empty())
                .unwrap_or(false),
            Err(_) => false,
        }
    }

    pub async fn ensure_folder(&mut self, name: &str) -> Result<String> {
        let folder = self.server_folder(name).await;
        if !self.exists(&folder).await {
            self.session.create(quote(&folder)).await.map_err(err)?;
            let _ = self.session.subscribe(quote(&folder)).await;
        }
        Ok(folder)
    }

    pub async fn select(&mut self, folder: &str) -> Result<async_imap::types::Mailbox> {
        self.session.select(quote(folder)).await.map_err(err)
    }

    pub async fn search(&mut self, query: &str) -> Result<Vec<u32>> {
        let mut uids: Vec<u32> = self.session.uid_search(query).await.map_err(err)?.into_iter().collect();
        uids.sort_unstable();
        Ok(uids)
    }

    pub async fn fetch(&mut self, uids: &[u32], items: &str) -> Result<Vec<Fetch>> {
        if uids.is_empty() {
            return Ok(Vec::new());
        }
        let set = uid_set(uids);
        self.session
            .uid_fetch(set, items)
            .await
            .map_err(err)?
            .try_collect()
            .await
            .map_err(err)
    }

    /// IDLE until new mail, `renew` passes, or `wake()` asks to stop waiting (checked every 30 s).
    pub async fn idle(self, renew: Duration, wake: impl Fn() -> bool) -> Result<Imap> {
        let Imap {
            session,
            caps,
            known_namespace,
        } = self;
        let mut handle = session.idle();
        handle.init().await.map_err(err)?;
        let start = std::time::Instant::now();
        while start.elapsed() < renew {
            let (wait, _stop) = handle.wait_with_timeout(IDLE_CHECK);
            if let async_imap::extensions::idle::IdleResponse::NewData(_) = wait.await.map_err(err)? {
                break;
            }
            if wake() {
                break;
            }
        }
        let session = handle.done().await.map_err(err)?;
        Ok(Imap {
            session,
            caps,
            known_namespace,
        })
    }

    pub async fn logout(mut self) {
        let _ = self.session.logout().await;
    }
}

pub fn uid_set(uids: &[u32]) -> String {
    uids.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

/// IMAP date for SINCE / BEFORE ("06-Nov-2026").
pub fn imap_date(date: chrono::NaiveDate) -> String {
    date.format("%d-%b-%Y").to_string()
}

pub fn flags_of(fetch: &Fetch) -> Vec<String> {
    fetch.flags().map(|flag| format!("{flag:?}")).collect()
}
