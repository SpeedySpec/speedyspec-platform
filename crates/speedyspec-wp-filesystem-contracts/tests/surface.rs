//! The ports are object-safe and keyed, and their values are plain values.

use std::cell::RefCell;

use speedyspec_php_serialize::{PhpKey, PhpValue};

use speedyspec_wp_filesystem_contracts::{
    ConnectionType, EditError, EditTarget, FILE_EDITOR, FILESYSTEM, FileEdit, FileEditor,
    Filesystem, FsConstants, FsContext, FsCredentials, FsError, FsMethod, LoopbackAuth, Resolved,
    Secret, Transports, keys,
};

struct Fake;

impl Filesystem for Fake {
    fn method(&self, context: &FsContext, relaxed: bool) -> FsMethod {
        match (context, relaxed) {
            (FsContext::Plugins, _) => FsMethod::Direct,
            (FsContext::Themes, true) => FsMethod::Ssh2,
            (FsContext::Path(path), _) => FsMethod::Other(path.clone()),
            (FsContext::Themes, false) => FsMethod::FtpExt,
        }
    }

    fn connect(
        &self,
        resolved: &Resolved,
        _context: &FsContext,
        _relaxed: bool,
    ) -> Result<(), Option<FsError>> {
        match resolved {
            Resolved::Direct => Ok(()),
            Resolved::Credentials(c) if c.username.is_empty() => Err(None),
            Resolved::Credentials(_) => Err(Some(FsError {
                code: "fs_unavailable".to_owned(),
                message: "Could not access filesystem.".to_owned(),
            })),
        }
    }

    fn transports(&self) -> Transports {
        Transports {
            ftp_ext: true,
            sockets: false,
            ssh2: false,
        }
    }

    fn constants(&self) -> FsConstants {
        FsConstants::default()
    }
}

#[derive(Default)]
struct Editor {
    seen: RefCell<Vec<String>>,
}

impl FileEditor for Editor {
    fn edit(&self, edit: &FileEdit, loopback: Option<&LoopbackAuth>) -> Result<(), EditError> {
        self.seen.borrow_mut().push(edit.file.clone());
        if loopback.is_none() {
            return Err(EditError {
                code: "php_error".to_owned(),
                message: "no loopback".to_owned(),
                data: PhpValue::Array(vec![
                    (
                        PhpKey::Str(b"type".to_vec()),
                        PhpValue::Str(b"E_ERROR".to_vec()),
                    ),
                    (
                        PhpKey::Str(b"file".to_vec()),
                        PhpValue::Str(edit.file.clone().into_bytes()),
                    ),
                    (PhpKey::Str(b"line".to_vec()), PhpValue::Int(3)),
                ]),
            });
        }
        Ok(())
    }
}

#[test]
fn ports_are_object_safe_and_keyed() {
    let fs: Box<dyn Filesystem> = Box::new(Fake);
    assert_eq!(fs.method(&FsContext::Plugins, false), FsMethod::Direct);
    assert_eq!(fs.method(&FsContext::Themes, true), FsMethod::Ssh2);
    assert_eq!(
        fs.method(&FsContext::Path("/x".to_owned()), false),
        FsMethod::Other("/x".to_owned())
    );
    assert_eq!(
        fs.connect(&Resolved::Direct, &FsContext::Plugins, false),
        Ok(())
    );
    let credentials = FsCredentials {
        hostname: "h".to_owned(),
        port: None,
        username: String::new(),
        password: Secret::new(String::new()),
        public_key: Secret::new(String::new()),
        private_key: Secret::new(String::new()),
        connection_type: ConnectionType::Ssh,
    };
    assert_eq!(
        fs.connect(
            &Resolved::Credentials(credentials),
            &FsContext::Plugins,
            false
        ),
        Err(None)
    );
    assert!(fs.transports().ftp_ext);
    assert_eq!(fs.constants().fs_method, None);

    let editor: Box<dyn FileEditor> = Box::new(Editor::default());
    let edit = FileEdit {
        target: EditTarget::Plugin("akismet/akismet.php".to_owned()),
        file: "akismet/akismet.php".to_owned(),
        new_content: "<?php".to_owned(),
        nonce: "n".to_owned(),
    };
    let error = editor.edit(&edit, None).unwrap_err();
    let PhpValue::Array(fields) = &error.data else {
        panic!("the error data is an array");
    };
    assert!(matches!(
        fields
            .iter()
            .find(|(k, _)| *k == PhpKey::Str(b"line".to_vec())),
        Some((_, PhpValue::Int(3)))
    ));
    let auth = LoopbackAuth {
        cookie_name: "c".to_owned(),
        cookie_value: Secret::new("v".to_owned()),
    };
    assert!(editor.edit(&edit, Some(&auth)).is_ok());

    assert_eq!(FILESYSTEM, "SpeedySpec\\WpFilesystem\\Filesystem");
    assert_eq!(FILE_EDITOR, "SpeedySpec\\WpFilesystem\\FileEditor");
    assert_eq!(keys::FILESYSTEM, FILESYSTEM);
    assert_eq!(keys::FILE_EDITOR, FILE_EDITOR);
}

#[test]
fn values_are_plain_values() {
    let error = FsError {
        code: "c".to_owned(),
        message: "m".to_owned(),
    };
    assert_eq!(error.clone(), error);
    assert_eq!(
        FsContext::Path("a".to_owned()).clone(),
        FsContext::Path("a".to_owned())
    );
    assert_ne!(ConnectionType::Ftp, ConnectionType::Ftps);
}
