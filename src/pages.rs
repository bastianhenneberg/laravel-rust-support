//! A package's pages and components for the application's frontend.
//!
//! They come with the package's crate, so `cargo update` brings the pages that belong to its handlers; the package's
//! command, such as `laravel api-tokens:ui`, writes them into the application, where Vite builds them with its own
//! pages. They live in two folders below `resources/js` named after the package: `pages/vendor/<name>` for the pages
//! and `vendor/<name>` for what they share, `<name>` being the crate's name without `laravel-rust-`.
//!
//! The pages are built from the application's shadcn/ui components, which shadcn puts at `@/components/ui/<name>` in
//! every application, so they look like the rest of it. Nothing is written while one of them is missing.

// `laravel-rust-wayfinder` writes its generated files by the same rule, never through a symbolic link, in its
// `src/files.rs`. A change to the rule belongs in both.

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

/// The pages a package brings, by their path below `resources/js`, with their contents.
///
/// A package builds it with [`pages!`](crate::pages!), which reads each file from the package's own `resources/js`
/// when it compiles, and calls it from its command and from its `assert_ui_current`. Here this crate stands in for a
/// package, with the two files of its repository:
///
/// ```
/// use laravel_rust_support::Pages;
///
/// const PAGES: Pages =
///     laravel_rust_support::pages!["pages/vendor/support/Example.tsx", "vendor/support/frame.tsx"];
///
/// let application = tempfile::tempdir()?;
/// let resources_js = application.path().join("resources/js");
/// std::fs::create_dir_all(resources_js.join("components/ui"))?;
/// for component in PAGES.shadcn_components() {
///     std::fs::write(resources_js.join(format!("components/ui/{component}.tsx")), "export {};")?;
/// }
///
/// let written = PAGES.write(&resources_js).map_err(std::io::Error::other)?;
/// assert_eq!(
///     written.to_string(),
///     format!(
///         "The pages of laravel-rust-support {} are in resources/js/pages/vendor/support and \
///          resources/js/vendor/support.",
///         env!("CARGO_PKG_VERSION"),
///     ),
/// );
/// PAGES.assert_current(&resources_js);
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct Pages {
    package: &'static str,
    version: &'static str,
    files: &'static [(&'static str, &'static str)],
}

/// The [`Pages`] of the crate it is written in: its name and version, and each file read from its `resources/js`.
///
/// Paths are below `resources/js`, the same in the package and in the application. They are checked when the crate
/// compiles, wherever the pages are kept, so a path outside the package's two folders never reaches a running
/// command:
///
/// ```compile_fail,E0080
/// let pages = laravel_rust_support::pages!["vendor/support//frame.tsx"];
/// ```
#[macro_export]
macro_rules! pages {
    ($($path:literal),+ $(,)?) => {
        const {
            $crate::Pages::new(
                ::core::env!("CARGO_PKG_NAME"),
                ::core::env!("CARGO_PKG_VERSION"),
                &[$((
                    $path,
                    ::core::include_str!(::core::concat!(::core::env!("CARGO_MANIFEST_DIR"), "/resources/js/", $path)),
                )),+],
            )
        }
    };
}

/// The package and version, and each file by its path and length: the contents would fill a log line or a test's
/// failure with every page.
impl fmt::Debug for Pages {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let files: Vec<(&str, usize)> = self
            .files
            .iter()
            .map(|(path, contents)| (*path, contents.len()))
            .collect();
        f.debug_struct("Pages")
            .field("package", &self.package)
            .field("version", &self.version)
            .field("files", &files)
            .finish()
    }
}

/// Where the application's shadcn/ui components are imported from, and where they lie below `resources/js`.
const SHADCN_IMPORT: &str = "'@/components/ui/";
const SHADCN_FOLDER: &str = "components/ui";

impl Pages {
    /// The pages of `package` in `version`: each file by its path below `resources/js` and its contents.
    /// [`pages!`](crate::pages!) fills them in for the crate it is written in.
    ///
    /// # Panics
    ///
    /// When a path doesn't lie below the package's two folders, `pages/vendor/<name>/` and `vendor/<name>/`, or
    /// holds an empty part, `.` or `..`: the command writes only there. A package named only `laravel-rust-` has no
    /// such folders. In a `const`, as with `pages!`, the package doesn't compile:
    ///
    /// ```
    /// # use laravel_rust_support::Pages;
    /// const PAGES: Pages = Pages::new("laravel-rust-api-tokens", "1.0.0", &[("vendor/api-tokens/ui.tsx", "")]);
    /// ```
    ///
    /// ```compile_fail
    /// # use laravel_rust_support::Pages;
    /// const PAGES: Pages = Pages::new("laravel-rust-api-tokens", "1.0.0", &[("vendor/api-tokens/../app.tsx", "")]);
    /// ```
    #[must_use]
    pub const fn new(
        package: &'static str,
        version: &'static str,
        files: &'static [(&'static str, &'static str)],
    ) -> Self {
        let mut index = 0;
        while index < files.len() {
            assert!(
                in_the_package_folders(package, files[index].0),
                "a page's path lies below pages/vendor/<name>/ or vendor/<name>/, without an empty part, `.` or `..`"
            );
            index += 1;
        }

        Self {
            package,
            version,
            files,
        }
    }

    /// The crate the pages come with, such as `laravel-rust-api-tokens`.
    #[must_use]
    pub const fn package(&self) -> &'static str {
        self.package
    }

    /// The crate's version, which the first line of every written file names.
    #[must_use]
    pub const fn version(&self) -> &'static str {
        self.version
    }

    /// The command that writes the pages, such as `laravel api-tokens:ui`.
    #[must_use]
    pub fn command(&self) -> String {
        format!("laravel {}:ui", self.name())
    }

    /// The two folders below `resources/js` that belong to the package: its pages and what they share.
    #[must_use]
    pub fn folders(&self) -> [String; 2] {
        [
            format!("pages/vendor/{}", self.name()),
            format!("vendor/{}", self.name()),
        ]
    }

    /// The shadcn/ui components the files import, by name, as `npx shadcn add` takes them.
    #[must_use]
    pub fn shadcn_components(&self) -> BTreeSet<&'static str> {
        self.files
            .iter()
            .flat_map(|(_, contents)| contents.split(SHADCN_IMPORT).skip(1))
            .filter_map(|rest| rest.split_once('\''))
            .map(|(name, _)| name)
            .collect()
    }

    /// Writes the pages into `resources_js`, replacing what an earlier version wrote there and removing what it no
    /// longer has.
    ///
    /// # Errors
    ///
    /// Writes nothing while a shadcn/ui component the pages use is missing, or while a file of the application's own
    /// or a symbolic link is where a page goes, and says what to do. Fails when a file can't be read, written or
    /// removed.
    pub fn write(&self, resources_js: &Path) -> Result<Written, Refusal> {
        let missing: Vec<&'static str> = self
            .shadcn_components()
            .into_iter()
            .filter(|name| !resources_js.join(SHADCN_FOLDER).join(format!("{name}.tsx")).exists())
            .collect();
        if !missing.is_empty() {
            return Err(Refusal::MissingComponents {
                pages: *self,
                components: missing,
            });
        }

        let in_the_way = self.in_the_way(resources_js)?;
        if !in_the_way.is_empty() {
            return Err(Refusal::InTheWay {
                pages: *self,
                paths: in_the_way,
            });
        }

        for (path, contents) in self.files {
            let target = resources_js.join(path);
            self.write_file(&target, &self.written(contents))
                .map_err(|source| Refusal::io(Action::Write, target, source))?;
        }
        for folder in self.folders() {
            let folder = resources_js.join(folder);
            for file in self.left_over(&folder)? {
                fs::remove_file(&file).map_err(|source| Refusal::io(Action::Remove, file.clone(), source))?;
                remove_emptied_folders(&file, &folder)
                    .map_err(|source| Refusal::io(Action::Tidy, folder.clone(), source))?;
            }
        }

        Ok(Written { pages: *self })
    }

    /// The files in the package's folders of `resources_js` that aren't this version's: missing, different, or not
    /// the package's at all. Empty when the application's copy is current.
    #[must_use]
    pub fn outdated(&self, resources_js: &Path) -> Vec<String> {
        let mut outdated: Vec<String> = self
            .files
            .iter()
            .filter(|(path, contents)| !self.is_current(resources_js, path, contents))
            .map(|(path, _)| (*path).to_owned())
            .collect();
        for folder in self.folders() {
            match files_in(&resources_js.join(&folder), &folder) {
                Ok(files) => outdated.extend(files.into_iter().filter(|path| !self.lists(path))),
                Err(error) => outdated.push(format!("{folder} ({error})")),
            }
        }

        outdated
    }

    /// Fails the test when the application's copy of the pages, in `resources_js`, isn't the one of this version.
    ///
    /// A package calls it from its own `assert_ui_current`, which an application calls in a test, so `cargo update`
    /// turns the suite red until the command ran.
    ///
    /// # Panics
    ///
    /// When a file is missing, differs, or doesn't belong to the package.
    pub fn assert_current(&self, resources_js: &Path) {
        let outdated = self.outdated(resources_js);

        assert!(
            outdated.is_empty(),
            "The pages of {} in {} aren't the ones of version {}: {}. Run `{}`.",
            self.package,
            resources_js.display(),
            self.version,
            outdated.join(", "),
            self.command(),
        );
    }

    /// The files in the package's folders of `resources_js` that the list doesn't name. A package's own test calls it
    /// on its `resources/js`, so a new page can't be left out of the list.
    ///
    /// # Errors
    ///
    /// When a folder can't be read.
    pub fn unlisted(&self, resources_js: &Path) -> io::Result<Vec<String>> {
        let mut unlisted = Vec::new();
        for folder in self.folders() {
            unlisted.extend(
                files_in(&resources_js.join(&folder), &folder)?
                    .into_iter()
                    .filter(|path| !self.lists(path)),
            );
        }

        Ok(unlisted)
    }

    /// The crate's name without `laravel-rust-`, as in the folders and the command.
    fn name(&self) -> &'static str {
        self.package.strip_prefix("laravel-rust-").unwrap_or(self.package)
    }

    fn lists(&self, path: &str) -> bool {
        self.files.iter().any(|(file, _)| *file == path)
    }

    /// How every file the command wrote begins, whichever version wrote it. The command replaces and removes only
    /// these.
    fn header(&self) -> String {
        format!("// Generated by {} ", self.package)
    }

    /// A file as the application gets it: with a first line that says where it comes from.
    fn written(&self, contents: &str) -> String {
        format!(
            "{}{}. Run `{}` after updating it; don't edit this file.\n{contents}",
            self.header(),
            self.version,
            self.command(),
        )
    }

    /// Whether the file at `path` is this version's, reached through no symbolic link, as the command writes it.
    fn is_current(&self, resources_js: &Path, path: &str, contents: &str) -> bool {
        let mut on_the_way = resources_js.to_path_buf();
        let through_no_link = Path::new(path).components().all(|component| {
            on_the_way.push(component);
            fs::symlink_metadata(&on_the_way).is_ok_and(|metadata| !metadata.is_symlink())
        });

        through_no_link && fs::read_to_string(&on_the_way).ok() == Some(self.written(contents))
    }

    fn written_by_the_command(&self, path: &Path) -> bool {
        fs::read_to_string(path).is_ok_and(|contents| contents.starts_with(&self.header()))
    }

    /// The paths below `root` that keep the command from writing, and why: a file of the application's own where a
    /// page or its temporary file goes, or a symbolic link on the way to one, which could lead the writing elsewhere.
    fn in_the_way(&self, root: &Path) -> Result<Vec<(PathBuf, Obstacle)>, Refusal> {
        let mut found = Vec::new();
        for (path, _) in self.files {
            let target = root.join(path);
            let mut on_the_way = root.to_path_buf();
            for component in Path::new(path).components() {
                on_the_way.push(component);
                let Some(metadata) = metadata(&on_the_way)? else { break };
                let reason = if metadata.is_symlink() {
                    Some(Obstacle::SymbolicLink)
                } else if on_the_way == target && metadata.is_dir() {
                    Some(Obstacle::FolderWhereAFileGoes)
                } else if on_the_way == target {
                    (!self.written_by_the_command(&target)).then_some(Obstacle::NotWrittenByTheCommand)
                } else {
                    (!metadata.is_dir()).then_some(Obstacle::FileWhereAFolderGoes)
                };
                if let Some(reason) = reason {
                    found.push((on_the_way.clone(), reason));
                    break;
                }
            }
            let temporary = self.temporary(&target);
            if let Some(metadata) = metadata(&temporary)? {
                let reason = if metadata.is_symlink() {
                    Obstacle::SymbolicLink
                } else {
                    Obstacle::TemporaryFile
                };
                found.push((temporary, reason));
            }
        }
        found.sort();
        found.dedup();

        Ok(found)
    }

    /// Where [`write_file`](Self::write_file) puts a file before it replaces `path`.
    fn temporary(&self, path: &Path) -> PathBuf {
        let mut temporary = path.as_os_str().to_owned();
        temporary.push(format!(".{}-tmp", self.name()));
        temporary.into()
    }

    /// Replace a file in one step, so Vite never sees it half written. The temporary file must not exist yet, so
    /// neither a file nor a symbolic link there is written to.
    fn write_file(&self, path: &Path, contents: &str) -> io::Result<()> {
        if fs::read_to_string(path).is_ok_and(|current| current == contents) {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temporary = self.temporary(path);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?
            .write_all(contents.as_bytes())?;
        fs::rename(&temporary, path)
    }

    /// The files an earlier version wrote into `folder` that this one doesn't: plain files with the header. Symbolic
    /// links are never followed.
    fn left_over(&self, folder: &Path) -> Result<Vec<PathBuf>, Refusal> {
        let files = plain_files_in(folder).map_err(|source| Refusal::io(Action::Read, folder.to_path_buf(), source))?;

        Ok(files
            .into_iter()
            .filter(|file| {
                !self.files.iter().any(|(path, _)| file.ends_with(path)) && self.written_by_the_command(file)
            })
            .collect())
    }
}

/// What [`Pages::write`] did; `Display` says it as the command prints it.
#[derive(Debug, Clone, Copy)]
pub struct Written {
    pages: Pages,
}

impl Written {
    /// The pages that were written.
    #[must_use]
    pub const fn pages(&self) -> Pages {
        self.pages
    }
}

impl fmt::Display for Written {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [pages, shared] = self.pages.folders();
        write!(
            f,
            "The pages of {} {} are in resources/js/{pages} and resources/js/{shared}.",
            self.pages.package, self.pages.version,
        )
    }
}

/// Why [`Pages::write`] wrote nothing, or stopped; `Display` says what to do, as the command prints it.
#[derive(Debug)]
#[non_exhaustive]
pub enum Refusal {
    /// The application lacks shadcn/ui components the pages import, by name.
    MissingComponents {
        /// The pages that need them.
        pages: Pages,
        /// Their names, as `npx shadcn add` takes them.
        components: Vec<&'static str>,
    },
    /// Something of the application's own is where a page goes, or a symbolic link is on the way.
    InTheWay {
        /// The pages that would go there.
        pages: Pages,
        /// Each path, and why it is in the way.
        paths: Vec<(PathBuf, Obstacle)>,
    },
    /// A file or folder couldn't be read, written or removed.
    Io {
        /// What was to be done.
        action: Action,
        /// Where.
        path: PathBuf,
        /// What the system said.
        source: io::Error,
    },
}

impl Refusal {
    fn io(action: Action, path: PathBuf, source: io::Error) -> Self {
        Self::Io { action, path, source }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingComponents { pages, components } => write!(
                f,
                "The pages of {} need these shadcn/ui components in resources/js/{SHADCN_FOLDER}: {}. Add them with \
                 `npx shadcn@latest add {}`, then run `{}` again.",
                pages.package,
                components.join(", "),
                components.join(" "),
                pages.command(),
            ),
            Self::InTheWay { pages, paths } => {
                let paths: Vec<String> = paths
                    .iter()
                    .map(|(path, reason)| format!("{} ({reason})", path.display()))
                    .collect();
                write!(
                    f,
                    "{} doesn't replace what isn't its own: {}. Move or delete it, then run `{}` again.",
                    pages.package,
                    paths.join(", "),
                    pages.command(),
                )
            }
            Self::Io { action, path, source } => write!(f, "can't {action} {}: {source}", path.display()),
        }
    }
}

/// Why a path is in the way of the pages; `Display` says it in English, a package that speaks other languages names
/// each in its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Obstacle {
    /// A symbolic link where a page goes or on the way to it, which could lead the writing elsewhere.
    SymbolicLink,
    /// A folder where a page goes.
    FolderWhereAFileGoes,
    /// A file where a page goes that the command didn't write: the application's own.
    NotWrittenByTheCommand,
    /// A file where the folder of a page goes.
    FileWhereAFolderGoes,
    /// Something where the command puts a page while writing it: left from an interrupted run, or the application's.
    TemporaryFile,
}

impl fmt::Display for Obstacle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SymbolicLink => "a symbolic link, which the command doesn't write through",
            Self::FolderWhereAFileGoes => "a folder where the command writes a file",
            Self::NotWrittenByTheCommand => "doesn't start with the line that says the command wrote it",
            Self::FileWhereAFolderGoes => "a file where the command needs a folder",
            Self::TemporaryFile => {
                "where the command puts a file while writing it: left from an interrupted run, or yours"
            }
        })
    }
}

/// What [`Pages::write`] was doing with a file or folder when the system refused; `Display` gives the English verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Action {
    /// Reading a file, a folder or what lies at a path.
    Read,
    /// Writing a page.
    Write,
    /// Removing a page an earlier version wrote.
    Remove,
    /// Removing the folders that removing it left empty.
    Tidy,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Remove => "remove",
            Self::Tidy => "tidy",
        })
    }
}

impl Error for Refusal {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::MissingComponents { .. } | Self::InTheWay { .. } => None,
        }
    }
}

/// Whether `path` lies below one of the two folders of `package`, through plain names only.
const fn in_the_package_folders(package: &str, path: &str) -> bool {
    let name = match after(package.as_bytes(), b"laravel-rust-") {
        Some(name) => name,
        None => package.as_bytes(),
    };
    if name.is_empty() {
        return false;
    }
    let below_vendor = match after(path.as_bytes(), b"pages/vendor/") {
        Some(rest) => rest,
        None => match after(path.as_bytes(), b"vendor/") {
            Some(rest) => rest,
            None => return false,
        },
    };
    match after(below_vendor, name) {
        Some(below_name) => match after(below_name, b"/") {
            Some(below_folder) => plain_names(below_folder),
            None => false,
        },
        None => false,
    }
}

/// What follows `prefix` in `bytes`, if they begin with it.
const fn after<'a>(bytes: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    let Some((head, rest)) = bytes.split_at_checked(prefix.len()) else {
        return None;
    };
    let mut index = 0;
    while index < prefix.len() {
        if head[index] != prefix[index] {
            return None;
        }
        index += 1;
    }

    Some(rest)
}

/// Whether every part of `path` between slashes is a plain name: not empty, not `.` or `..`, without a backslash.
const fn plain_names(path: &[u8]) -> bool {
    let mut start = 0;
    let mut index = 0;
    while index <= path.len() {
        if index == path.len() || path[index] == b'/' {
            let part = index - start;
            if part == 0 || (part <= 2 && path[start] == b'.' && (part == 1 || path[start + 1] == b'.')) {
                return false;
            }
            start = index + 1;
        } else if path[index] == b'\\' {
            return false;
        }
        index += 1;
    }

    true
}

/// What is at `path`, if anything. Below a file there is nothing, so the file itself is named as in the way.
fn metadata(path: &Path) -> Result<Option<fs::Metadata>, Refusal> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => Ok(None),
        Err(error) => Err(Refusal::io(Action::Read, path.to_path_buf(), error)),
    }
}

/// The plain files below `folder`, through its folders but not through symbolic links.
fn plain_files_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            files.extend(plain_files_in(&entry.path())?);
        } else if file_type.is_file() {
            files.push(entry.path());
        }
    }

    Ok(files)
}

/// Remove the folders that removing `file` left empty, up to `root`; empty folders of the application's own stay.
fn remove_emptied_folders(file: &Path, root: &Path) -> io::Result<()> {
    for folder in file.ancestors().skip(1).take_while(|folder| *folder != root) {
        if fs::read_dir(folder)?.next().is_some() {
            break;
        }
        fs::remove_dir(folder)?;
    }

    Ok(())
}

/// The files below `folder`, by their path under `resources/js` (`prefix` is `folder`'s). A symbolic link counts as a
/// file, whatever it points to.
fn files_in(folder: &Path, prefix: &str) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            files.extend(files_in(&entry.path(), &path)?);
        } else {
            files.push(path);
        }
    }

    Ok(files)
}
