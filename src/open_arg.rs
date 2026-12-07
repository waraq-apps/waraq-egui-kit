//! The open-file command-line contract.
//!
//! PDFWaraq's "Edit in WriteWaraq" starts `"WriteWaraq.exe" "<path>.docx"`. The app opens the first
//! argument that is an existing file; arguments that start with `-` (flags such as `--minimized`)
//! are ignored.
//!
//! Single-instance hand-off (a second launch passing its path to the running window) is specific to
//! each app and not done here: the usual way is a named pipe or a lock file in the app's data folder
//! that the second process writes the path into before it exits.

use std::{
    ffi::OsString,
    path::PathBuf,
};

/// The first existing file among `args` (the first item, the program name, is skipped).
pub fn open_arg_from<I>(args: I) -> Option<PathBuf>
where
    I: IntoIterator<Item = OsString>,
{
    args.into_iter().skip(1).find_map(|a| {
        if a.to_string_lossy().starts_with('-') {
            return None;
        }
        let p = PathBuf::from(a);
        p.is_file().then_some(p)
    })
}

/// [`open_arg_from`] over the process arguments.
pub fn open_arg() -> Option<PathBuf> {
    open_arg_from(std::env::args_os())
}
