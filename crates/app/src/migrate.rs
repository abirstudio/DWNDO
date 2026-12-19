//! One-time v0.1 → v2 migration: report what loading skipped, and remove the keychain
//! entries of debrid accounts (never site logins, never a user's files).
//!
//! The download list itself is filtered in `store.rs`; here the report goes to the log, the
//! old account entries are deleted from the keychain, and the settings are marked for saving
//! with the new schema (App::new sets `dirty`).

use crate::secrets::{Fault, Vault};
use crate::store;

/// What the migration found and did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub skipped_downloads: usize,
    pub removed_accounts: usize,
    pub from_schema: u32,
}

impl Report {
    /// Whether the list or settings need writing back after the migration.
    pub fn changed(&self) -> bool {
        self.skipped_downloads > 0
            || self.removed_accounts > 0
            || self.from_schema != crate::settings::SCHEMA
    }
}

/// Migrate once, after `store::load()`, with the app's vault.
pub fn run(loaded: &store::Loaded) -> Report {
    let report = run_with(
        &crate::secrets::vault(),
        loaded.migration.skipped_removed,
        loaded.migration.removed_accounts,
        loaded.migration.from_schema,
    );
    if report.changed() {
        tracing::info!(
            "migration: skipped {} removed downloads, removed {} debrid accounts (schema {})",
            report.skipped_downloads,
            report.removed_accounts,
            report.from_schema
        );
    }
    report
}

/// Run the migration against `vault`, given what `store::load()` counted. Split out so tests
/// can use the in-memory keychain without touching the system's.
pub(crate) fn run_with(
    vault: &Vault,
    skipped_downloads: usize,
    removed_accounts: usize,
    from_schema: u32,
) -> Report {
    let mut removed = 0;
    for n in 1..=removed_accounts {
        let key = format!("debrid/{n}");
        match vault.forget_key(&key) {
            Ok(()) => removed += 1,
            // No usable keychain now: the next save's sweep removes what is no longer named
            // once the keyring answers.
            Err(fault @ (Fault::Locked | Fault::Missing)) => {
                tracing::warn!(
                    "migration: {key} can't be removed from the keychain ({fault}); left for the next save"
                );
                break;
            }
            Err(fault) => tracing::warn!(
                "migration: {key} couldn't be removed from the keychain ({fault}); left for the next save"
            ),
        }
    }
    Report {
        skipped_downloads,
        removed_accounts: removed,
        from_schema,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::Memory;
    use std::sync::Arc;

    const SERVICE: &str = "DWNDO-test-unit";
    const SCOPE: &str = "aaaa0012";

    struct TestVault {
        mem: Arc<Memory>,
        inner: Arc<Vault>,
    }

    impl std::ops::Deref for TestVault {
        type Target = Vault;
        fn deref(&self) -> &Vault {
            &self.inner
        }
    }

    impl TestVault {
        fn new() -> Self {
            let mem = Arc::new(Memory::default());
            let inner = Arc::new(Vault::new(
                Box::new(mem.clone()),
                SERVICE,
                SCOPE,
                true,
                false,
            ));
            TestVault { mem, inner }
        }

        fn put(&self, key: &str, secret: &str) {
            self.mem.entries.lock().unwrap().insert(
                (SERVICE.to_owned(), format!("{SCOPE}/{key}")),
                ("DWNDO-test".into(), secret.into()),
            );
        }

        fn get(&self, key: &str) -> Option<String> {
            let e = self.mem.entries.lock().unwrap();
            e.get(&(SERVICE.to_owned(), format!("{SCOPE}/{key}")))
                .map(|(_, s)| s.clone())
        }
    }

    #[test]
    fn migration_removes_debrid_keys_but_keeps_site_logins() {
        let vault = TestVault::new();
        vault.put("debrid/1", "secret-a");
        vault.put("login/1", "secret-b");
        let report = run_with(&vault, 3, 1, 0);
        assert_eq!(report.skipped_downloads, 3);
        assert_eq!(report.removed_accounts, 1);
        assert!(vault.get("debrid/1").is_none());
        assert_eq!(vault.get("login/1").as_deref(), Some("secret-b"));
    }

    #[test]
    fn a_current_list_changes_nothing() {
        let vault = TestVault::new();
        let report = run_with(&vault, 0, 0, crate::settings::SCHEMA);
        assert!(!report.changed());
    }

    #[test]
    fn a_locked_keychain_leaves_debrid_keys_for_the_next_save() {
        let vault = TestVault::new();
        vault.put("debrid/1", "secret-a");
        *vault.mem.fault.lock().unwrap() = Some(Fault::Locked);
        let report = run_with(&vault, 0, 1, 1);
        assert_eq!(report.removed_accounts, 0);
        assert!(report.changed(), "the schema still upgrades");
        assert_eq!(vault.get("debrid/1").as_deref(), Some("secret-a"));
    }
}
