//! The ports are object-safe and keyed, and their values are plain values.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_filesystem_contracts::{FsError, Resolved};

use speedyspec_wp_upgrader_contracts::{
    ExtensionKind, InstallOutcome, ItemOutcome, PackageError, PackageSource, StoredPackage,
    UPGRADER, UPLOADED_PACKAGES, UpgradeOutcome, Upgrader, UpgraderError, UpgraderSkin,
    UploadedFile, UploadedPackages, keys,
};

#[derive(Default)]
struct Skin {
    feedback: RefCell<Vec<String>>,
}

impl UpgraderSkin for Skin {
    fn request_credentials(
        &self,
        error: Option<&FsError>,
        _context: &str,
        relaxed: bool,
    ) -> Option<Resolved> {
        (error.is_none() && relaxed).then_some(Resolved::Direct)
    }
    fn feedback(&self, message: &str) {
        self.feedback.borrow_mut().push(message.to_owned());
    }
    fn error(&self, _error: &UpgraderError) {}
    fn overwrite(&self) -> &str {
        "update-plugin"
    }
    fn api(&self) -> Option<&PhpValue> {
        None
    }
    fn hide_process_failed(&self, error: &UpgraderError) -> bool {
        error.code == "up_to_date"
    }
}

struct Fake;

impl Upgrader for Fake {
    fn upgrade_plugins(&self, files: &[String], skin: &dyn UpgraderSkin) -> UpgradeOutcome {
        skin.feedback("Updating");
        UpgradeOutcome {
            items: files
                .iter()
                .map(|f| (f.clone(), ItemOutcome::UpToDate))
                .collect(),
            skin_result: None,
            connected: true,
        }
    }
    fn upgrade_themes(&self, stylesheets: &[String], _skin: &dyn UpgraderSkin) -> UpgradeOutcome {
        UpgradeOutcome {
            items: BTreeMap::from_iter(stylesheets.iter().map(|s| {
                (
                    s.clone(),
                    ItemOutcome::Updated {
                        destination_name: s.clone(),
                    },
                )
            })),
            skin_result: None,
            connected: false,
        }
    }
    fn install_plugin(
        &self,
        source: &PackageSource,
        overwrite: &str,
        _skin: &dyn UpgraderSkin,
    ) -> InstallOutcome {
        InstallOutcome {
            installed: matches!(source, PackageSource::Local(_)) && overwrite.is_empty(),
            skin_result: None,
            source_selection_error: None,
            item: Some("akismet/akismet.php".to_owned()),
            destination_name: Some("akismet".to_owned()),
            new_data: Some(PhpValue::Null),
        }
    }
    fn install_theme(
        &self,
        _source: &PackageSource,
        _overwrite: &str,
        _skin: &dyn UpgraderSkin,
    ) -> InstallOutcome {
        InstallOutcome {
            installed: false,
            skin_result: Some(UpgraderError {
                code: "incompatible_archive".to_owned(),
                message: "Incompatible Archive.".to_owned(),
                data: PhpValue::Null,
            }),
            source_selection_error: None,
            item: None,
            destination_name: None,
            new_data: None,
        }
    }
    fn strings_up_to_date(&self, kind: ExtensionKind) -> String {
        match kind {
            ExtensionKind::Plugin => "The plugin is at the latest version.".to_owned(),
            ExtensionKind::Theme => "The theme is at the latest version.".to_owned(),
        }
    }
}

struct Packages;

impl UploadedPackages for Packages {
    fn store(&self, file: &UploadedFile, owner: u64) -> Result<StoredPackage, PackageError> {
        if file.error != 0 {
            return Err(PackageError {
                code: "upload_error".to_owned(),
                message: "failed".to_owned(),
            });
        }
        Ok(StoredPackage {
            id: 7,
            path: file.tmp_path.clone(),
            filename: file.name.clone(),
            owner,
            private: true,
            upgrader_context: true,
        })
    }
    fn find(&self, id: u64) -> Option<StoredPackage> {
        (id == 7).then(|| StoredPackage {
            id,
            path: PathBuf::from("/tmp/p.zip"),
            filename: "p.zip".to_owned(),
            owner: 1,
            private: true,
            upgrader_context: true,
        })
    }
    fn delete(&self, id: u64) -> bool {
        id == 7
    }
}

#[test]
fn ports_are_object_safe_and_keyed() {
    let skin = Skin::default();
    let skin: &dyn UpgraderSkin = &skin;
    assert!(matches!(
        skin.request_credentials(None, "/p", true),
        Some(Resolved::Direct)
    ));
    assert!(skin.request_credentials(None, "/p", false).is_none());
    assert_eq!(skin.overwrite(), "update-plugin");
    assert!(skin.api().is_none());

    let upgrader: Box<dyn Upgrader> = Box::new(Fake);
    let outcome = upgrader.upgrade_plugins(&["a/a.php".to_owned()], skin);
    assert!(outcome.connected);
    assert_eq!(outcome.items["a/a.php"], ItemOutcome::UpToDate);
    let outcome = upgrader.upgrade_themes(&["t".to_owned()], skin);
    assert!(!outcome.connected);
    let source = PackageSource::Local(PathBuf::from("/tmp/p.zip"));
    assert!(upgrader.install_plugin(&source, "", skin).installed);
    assert!(
        !upgrader
            .install_plugin(&source, "update-plugin", skin)
            .installed
    );
    let failed = upgrader.install_theme(
        &PackageSource::Url("https://x.test/t.zip".to_owned()),
        "",
        skin,
    );
    assert_eq!(failed.skin_result.unwrap().code, "incompatible_archive");
    assert_ne!(
        upgrader.strings_up_to_date(ExtensionKind::Plugin),
        upgrader.strings_up_to_date(ExtensionKind::Theme)
    );

    let packages: Box<dyn UploadedPackages> = Box::new(Packages);
    let file = UploadedFile {
        name: "p.zip".to_owned(),
        tmp_path: PathBuf::from("/tmp/php1"),
        size: 10,
        error: 0,
    };
    let stored = packages.store(&file, 3).unwrap();
    assert_eq!(
        (stored.owner, stored.private, stored.upgrader_context),
        (3, true, true)
    );
    let broken = UploadedFile { error: 1, ..file };
    assert_eq!(packages.store(&broken, 3).unwrap_err().code, "upload_error");
    assert_eq!(packages.find(7).unwrap().filename, "p.zip");
    assert!(packages.find(0).is_none());
    assert!(packages.delete(7));

    assert_eq!(UPGRADER, "SpeedySpec\\WpUpgrader\\Upgrader");
    assert_eq!(
        UPLOADED_PACKAGES,
        "SpeedySpec\\WpUpgrader\\UploadedPackages"
    );
    assert_eq!(keys::UPGRADER, UPGRADER);
    assert_eq!(keys::UPLOADED_PACKAGES, UPLOADED_PACKAGES);
}
