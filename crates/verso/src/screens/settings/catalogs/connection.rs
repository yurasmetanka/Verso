//! *Test the connection*: a short-lived thread that asks a catalog's address
//! for its feed, with a mailbox of its own so that only the newest answer
//! arrives.

use std::sync::{Arc, Mutex};

use crate::i18n::L10n;
use crate::lock::MutexExt;
use crate::opds::client::{Auth, CatalogueClient, ClientError};
use crate::platform::Waker;
use crate::platform::wifi::{Hold, Link, Wait};
use crate::store::Catalog;

/// Why *Test the connection* couldn't reach the catalog. The client
/// errors map onto the online lookup's words; an HTML answer is no
/// catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TestError {
    WifiOff,
    Connecting,
    NoConnection,
    Fetch(crate::net::FetchError),
    Login,
    Forbidden,
    NotFound,
    Status(u16),
    NotCatalog,
}

impl TestError {
    pub(super) fn message(&self, l10n: L10n) -> String {
        use crate::net::FetchError as F;
        let dev = crate::platform::device_name();
        match self {
            TestError::WifiOff => l10n.t("catalog-test-wifi-off").into_owned(),
            TestError::Connecting => l10n.t("online-err-connecting").into_owned(),
            TestError::NoConnection => l10n.t("online-err-no-connection").into_owned(),
            TestError::Fetch(F::Tls(_)) => l10n.fmt("online-err-tls", &[("device", dev.into())]),
            TestError::Fetch(F::Timeout) => l10n.t("online-err-timeout").into_owned(),
            TestError::Fetch(F::Unreachable(_)) => l10n.t("catalog-test-unreachable").into_owned(),
            TestError::Fetch(F::Status(429)) => l10n.t("online-err-busy").into_owned(),
            TestError::Fetch(F::Status(code)) => l10n.fmt("online-err-status", &[("code", (*code).into())]),
            TestError::Fetch(F::TooLarge(_)) => l10n.t("online-err-too-large").into_owned(),
            TestError::Fetch(_) => l10n.t("online-err-unreadable").into_owned(),
            TestError::Login => l10n.t("catalog-test-login").into_owned(),
            TestError::Forbidden => l10n.t("catalog-test-forbidden").into_owned(),
            TestError::NotFound | TestError::NotCatalog => l10n.t("catalog-test-not-a-catalog").into_owned(),
            TestError::Status(code) => l10n.fmt("online-err-status", &[("code", (*code).into())]),
        }
    }

    /// For the log: the kind only, never a URL (a Kavita address holds its
    /// API key).
    fn kind(&self) -> String {
        match self {
            TestError::WifiOff => "wifi off".into(),
            TestError::Connecting => "connecting".into(),
            TestError::NoConnection => "no connection".into(),
            TestError::Fetch(e) => ClientError::Fetch(e.clone()).kind(),
            TestError::Login => ClientError::Login.kind(),
            TestError::Forbidden => ClientError::Forbidden.kind(),
            TestError::NotFound => ClientError::NotFound.kind(),
            TestError::Status(code) => ClientError::Status(*code).kind(),
            TestError::NotCatalog => "not a catalog".into(),
        }
    }
}

impl From<ClientError> for TestError {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::Login => TestError::Login,
            ClientError::Forbidden => TestError::Forbidden,
            ClientError::NotFound => TestError::NotFound,
            ClientError::Status(code) => TestError::Status(code),
            ClientError::Fetch(e) => TestError::Fetch(e),
            ClientError::Save(_) => TestError::NoConnection,
        }
    }
}

struct TestMailbox {
    inner: Mutex<TestInbox>,
    waker: Waker,
}

#[derive(Default)]
struct TestInbox {
    latest: u64,
    reply: Option<(u64, Result<(), TestError>)>,
}

pub(super) struct TestService {
    keeper: Arc<crate::platform::wifi::Keeper>,
    /// For tests: how `wifi::link` reads. Production reads the device.
    link: Box<dyn Fn() -> anyhow::Result<Link> + Send + Sync>,
    wait: std::time::Duration,
}

impl TestService {
    pub(super) fn new(keeper: Arc<crate::platform::wifi::Keeper>) -> Self {
        Self { keeper, link: Box::new(crate::platform::wifi::link), wait: crate::platform::wifi::CONNECT_WAIT }
    }

    #[cfg(test)]
    pub(super) fn for_test(
        keeper: Arc<crate::platform::wifi::Keeper>,
        link: Box<dyn Fn() -> anyhow::Result<Link> + Send + Sync>,
        wait: std::time::Duration,
    ) -> Self {
        Self { keeper, link, wait }
    }

    /// Test connection's answer: reach the network, then fetch the
    /// catalog's address and parse it as a feed. The address and
    /// login go only to the catalog's origin; errors are mapped
    /// before any logging, which names the host and the status only.
    fn check(&self, catalog: &Catalog, current: &dyn Fn() -> bool) -> Result<(), TestError> {
        let _hold: Option<Hold> = self.reach(current)?;
        let url = catalog.url.trim();
        let auth = Arc::new(Auth::new(url, catalog.username.clone(), catalog.password.clone()));
        let client = CatalogueClient::new(url, auth);
        let answer = client.get_feed(url, crate::opds::atom::FEED_LIMIT).map_err(TestError::from)?;
        let content_type = answer.content_type.as_deref().unwrap_or("");
        crate::opds::json::parse_any(&answer.body, &answer.final_url, content_type)
            .map_err(|_| TestError::NotCatalog)?;
        Ok(())
    }

    /// Gets on the network: in Automatic mode a hold that waits for
    /// it, in slices so an obsolete test lets its thread go; otherwise
    /// the link is read and Wi-Fi off is its own note.
    fn reach(&self, current: &dyn Fn() -> bool) -> Result<Option<Hold>, TestError> {
        if !self.keeper.auto() {
            match (self.link)() {
                Ok(Link::Off) => return Err(TestError::WifiOff),
                Ok(Link::Connecting) => return Err(TestError::Connecting),
                Ok(Link::Connected) => return Ok(None),
                Err(e) => {
                    log::warn!("catalogs: reading Wi-Fi state: {e:#}");
                    return Ok(None);
                }
            }
        }
        let hold = self.keeper.hold("a catalog test");
        let deadline = std::time::Instant::now() + self.wait;
        loop {
            let slice = deadline
                .saturating_duration_since(std::time::Instant::now())
                .min(std::time::Duration::from_millis(500));
            match hold.wait_connected(slice) {
                Ok(()) => return Ok(Some(hold)),
                Err(Wait::Failed) => return Err(TestError::NoConnection),
                Err(Wait::TimedOut) if std::time::Instant::now() >= deadline => return Err(TestError::NoConnection),
                Err(Wait::TimedOut) if !current() => return Err(TestError::NoConnection),
                Err(Wait::TimedOut) => {}
            }
        }
    }
}

/// One editor's test requests. Only the newest one's reply arrives;
/// Dropping the worker forgets it.
pub(super) struct TestWorker {
    service: Arc<TestService>,
    mailbox: Arc<TestMailbox>,
}

impl TestWorker {
    pub(super) fn new(service: Arc<TestService>, waker: Waker) -> Self {
        Self { service, mailbox: Arc::new(TestMailbox { inner: Mutex::default(), waker }) }
    }

    fn advance(&self) -> u64 {
        let mut inbox = self.mailbox.inner.lock_unpoisoned();
        inbox.latest += 1;
        inbox.reply = None;
        inbox.latest
    }

    /// Starts a test, replacing the one before. Returns its ID.
    pub(super) fn request(&self, catalog: Catalog) -> u64 {
        let id = self.advance();
        let service = self.service.clone();
        let mailbox = self.mailbox.clone();
        let spawned = std::thread::Builder::new().name("catalog-test".into()).spawn(move || {
            let current = {
                let mailbox = mailbox.clone();
                move || mailbox.inner.lock_unpoisoned().latest == id
            };
            let started = std::time::Instant::now();
            let result = service.check(&catalog, &current);
            log::info!(
                "catalog test at {}: {} after {:?}",
                crate::opds::client::log_host(catalog.url.trim()),
                result.as_ref().map_or_else(TestError::kind, |()| "ok".into()),
                started.elapsed()
            );
            {
                let mut inbox = mailbox.inner.lock_unpoisoned();
                if inbox.latest == id {
                    inbox.reply = Some((id, result));
                }
            }
            mailbox.waker.wake();
        });
        if let Err(e) = spawned {
            log::error!("starting a catalog test: {e}");
            let mut inbox = self.mailbox.inner.lock_unpoisoned();
            if inbox.latest == id {
                inbox.reply = Some((id, Err(TestError::NoConnection)));
            }
        }
        id
    }

    /// The newest test's reply, once.
    pub(super) fn receive(&self) -> Option<(u64, Result<(), TestError>)> {
        self.mailbox.inner.lock_unpoisoned().reply.take()
    }
}

impl Drop for TestWorker {
    fn drop(&mut self) {
        self.advance();
    }
}
