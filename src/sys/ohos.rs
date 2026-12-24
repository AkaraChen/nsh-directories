//! HarmonyOS / OpenHarmony (`target_env = "ohos"`).
//!
//! OHOS targets report `target_os = "linux"`, so without this module they would fall
//! through to upstream `lin.rs` and read `$HOME` / XDG variables that do not describe
//! an app sandbox. In `v0.7.0`, OHOS temporarily returns `None` until
//! `nsh-platform-harmonyos` `0.11` is published on crates.io (to be restored in
//! `v0.7.1`); the `files_dir`/`cache_dir` mapping logic below is kept intact.

use std::path::PathBuf;
#[cfg(all(target_env = "ohos", feature = "nsh"))]
use std::sync::OnceLock;

use crate::{BaseDirs, ProjectDirs, UserDirs};

/// App-private directories resolved from OpenHarmony `UIAbilityContext`.
#[cfg_attr(all(target_env = "ohos", not(test)), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OhosPaths {
    /// `abilityContext.filesDir`, e.g. `/data/storage/el2/base/haps/entry/files`.
    pub(crate) files_dir: PathBuf,
    /// `abilityContext.cacheDir`, e.g. `/data/storage/el2/base/haps/entry/cache`.
    pub(crate) cache_dir: PathBuf,
}

/// Maps `OhosPaths` into [`BaseDirs`].
pub(crate) fn base_dirs_from_paths(paths: &OhosPaths) -> BaseDirs {
    let home_dir = paths
        .files_dir
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| paths.files_dir.clone());

    BaseDirs {
        home_dir,
        cache_dir: paths.cache_dir.clone(),
        config_dir: paths.files_dir.clone(),
        config_local_dir: paths.files_dir.clone(),
        data_dir: paths.files_dir.clone(),
        data_local_dir: paths.files_dir.clone(),
        executable_dir: None,
        preference_dir: paths.files_dir.clone(),
        runtime_dir: None,
        state_dir: None,
    }
}

/// Formats `(qualifier, organization, application)` into a reverse-DNS bundle
/// segment matching upstream Apple/macOS and Android conventions (`com.Foo-Corp.Bar-App`).
pub(crate) fn format_project_path(qualifier: &str, organization: &str, application: &str) -> PathBuf {
    let organization = organization.replace(' ', "-");
    let application = application.replace(' ', "-");
    let parts: Vec<&str> = [qualifier, organization.as_str(), application.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    PathBuf::from(parts.join("."))
}

/// Maps `OhosPaths` and a relative `project_path` into [`ProjectDirs`].
pub(crate) fn project_dirs_from_paths(paths: &OhosPaths, project_path: PathBuf) -> ProjectDirs {
    let shared_dir = paths.files_dir.join(&project_path);

    ProjectDirs {
        cache_dir: paths.cache_dir.join(&project_path),
        config_dir: shared_dir.clone(),
        config_local_dir: shared_dir.clone(),
        data_dir: shared_dir.clone(),
        data_local_dir: shared_dir.clone(),
        preference_dir: shared_dir,
        project_path,
        runtime_dir: None,
        state_dir: None,
    }
}

/// Maps `OhosPaths` and project metadata into [`ProjectDirs`].
pub(crate) fn project_dirs_from_parts(
    paths: &OhosPaths,
    qualifier: &str,
    organization: &str,
    application: &str,
) -> ProjectDirs {
    let project_path = format_project_path(qualifier, organization, application);
    project_dirs_from_paths(paths, project_path)
}

/// On HarmonyOS / OpenHarmony, `UserDirs::new()` always returns `None`:
/// app sandboxes do not expose direct POSIX paths to shared user directories.
pub(crate) fn user_dirs_ohos() -> Option<UserDirs> {
    None
}

#[cfg(all(target_env = "ohos", feature = "nsh"))]
static OHOS_PATHS: OnceLock<OhosPaths> = OnceLock::new();

#[cfg(all(target_env = "ohos", feature = "nsh"))]
fn query_ohos_paths() -> Option<OhosPaths> {
    // Temporarily stubbed for v0.7.0 until `nsh-platform-harmonyos` 0.11 is published
    // on crates.io (`0.10` pulls `quickjs-jit =0.15.0`, conflicting with NSH 0.11's
    // `quickjs-jit =0.15.3` across all platforms).
    // Restore in v0.7.1 once `nsh-platform-harmonyos` 0.11 ships on crates.io:
    //   let files_dir = nsh_platform_harmonyos::files_dir()?;
    //   let cache_dir = nsh_platform_harmonyos::cache_dir()?;
    //   Some(OhosPaths { files_dir, cache_dir })
    None
}

#[cfg(all(target_env = "ohos", feature = "nsh"))]
fn ohos_paths() -> Option<&'static OhosPaths> {
    if let Some(cached) = OHOS_PATHS.get() {
        return Some(cached);
    }
    // Only cache successful lookups so a pre-initialization call returning
    // `None` does not permanently poison subsequent calls once an `NshSurface` exists.
    let queried = query_ohos_paths()?;
    let _ = OHOS_PATHS.set(queried);
    OHOS_PATHS.get()
}

#[cfg(all(target_env = "ohos", feature = "nsh"))]
pub(crate) fn base_dirs() -> Option<BaseDirs> {
    ohos_paths().map(base_dirs_from_paths)
}

#[cfg(all(target_env = "ohos", not(feature = "nsh")))]
pub(crate) fn base_dirs() -> Option<BaseDirs> {
    None
}

#[cfg(target_env = "ohos")]
pub(crate) fn user_dirs() -> Option<UserDirs> {
    user_dirs_ohos()
}

#[cfg(all(target_env = "ohos", feature = "nsh"))]
pub(crate) fn project_dirs_from_path(project_path: PathBuf) -> Option<ProjectDirs> {
    ohos_paths().map(|paths| project_dirs_from_paths(paths, project_path))
}

#[cfg(all(target_env = "ohos", not(feature = "nsh")))]
pub(crate) fn project_dirs_from_path(_project_path: PathBuf) -> Option<ProjectDirs> {
    None
}

#[cfg(all(target_env = "ohos", feature = "nsh"))]
pub(crate) fn project_dirs_from(qualifier: &str, organization: &str, application: &str) -> Option<ProjectDirs> {
    ohos_paths().map(|paths| project_dirs_from_parts(paths, qualifier, organization, application))
}

#[cfg(all(target_env = "ohos", not(feature = "nsh")))]
pub(crate) fn project_dirs_from(_qualifier: &str, _organization: &str, _application: &str) -> Option<ProjectDirs> {
    None
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn sample_paths() -> OhosPaths {
        OhosPaths {
            files_dir: PathBuf::from("/data/storage/el2/base/haps/entry/files"),
            cache_dir: PathBuf::from("/data/storage/el2/base/haps/entry/cache"),
        }
    }

    #[test]
    fn ohos_base_dirs_maps_context_directories() {
        let paths = sample_paths();
        let dirs = base_dirs_from_paths(&paths);
        assert_eq!(dirs.home_dir(), Path::new("/data/storage/el2/base/haps/entry"));
        assert_eq!(dirs.cache_dir(), Path::new("/data/storage/el2/base/haps/entry/cache"));
        assert_eq!(dirs.config_dir(), Path::new("/data/storage/el2/base/haps/entry/files"));
        assert_eq!(
            dirs.config_local_dir(),
            Path::new("/data/storage/el2/base/haps/entry/files")
        );
        assert_eq!(dirs.data_dir(), Path::new("/data/storage/el2/base/haps/entry/files"));
        assert_eq!(
            dirs.data_local_dir(),
            Path::new("/data/storage/el2/base/haps/entry/files")
        );
        assert_eq!(
            dirs.preference_dir(),
            Path::new("/data/storage/el2/base/haps/entry/files")
        );
        assert_eq!(dirs.executable_dir(), None);
        assert_eq!(dirs.runtime_dir(), None);
        assert_eq!(dirs.state_dir(), None);
    }

    #[test]
    fn ohos_project_dirs_formats_reverse_dns_and_verbatim_paths() {
        let paths = sample_paths();
        let proj = project_dirs_from_parts(&paths, "com", "Foo Corp", "Bar App");
        assert_eq!(proj.project_path(), Path::new("com.Foo-Corp.Bar-App"));
        assert_eq!(
            proj.cache_dir(),
            Path::new("/data/storage/el2/base/haps/entry/cache/com.Foo-Corp.Bar-App")
        );
        assert_eq!(
            proj.config_dir(),
            Path::new("/data/storage/el2/base/haps/entry/files/com.Foo-Corp.Bar-App")
        );
        assert_eq!(
            proj.config_local_dir(),
            Path::new("/data/storage/el2/base/haps/entry/files/com.Foo-Corp.Bar-App")
        );
        assert_eq!(
            proj.data_dir(),
            Path::new("/data/storage/el2/base/haps/entry/files/com.Foo-Corp.Bar-App")
        );
        assert_eq!(
            proj.data_local_dir(),
            Path::new("/data/storage/el2/base/haps/entry/files/com.Foo-Corp.Bar-App")
        );
        assert_eq!(
            proj.preference_dir(),
            Path::new("/data/storage/el2/base/haps/entry/files/com.Foo-Corp.Bar-App")
        );
        assert_eq!(proj.runtime_dir(), None);
        assert_eq!(proj.state_dir(), None);

        let empty_org = project_dirs_from_parts(&paths, "io.example", "", "My App");
        assert_eq!(empty_org.project_path(), Path::new("io.example.My-App"));

        let verbatim = project_dirs_from_paths(&paths, PathBuf::from("custom/nested"));
        assert_eq!(verbatim.project_path(), Path::new("custom/nested"));
        assert_eq!(
            verbatim.cache_dir(),
            Path::new("/data/storage/el2/base/haps/entry/cache/custom/nested")
        );
    }

    #[test]
    fn ohos_user_dirs_is_always_none() {
        assert_eq!(user_dirs_ohos(), None);
    }
}
