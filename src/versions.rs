//! <b style="font-variant:small-caps">versions.csv</b>

use crate::crates::CrateId;
use crate::ignore::IgnoredStr;
use crate::users::UserId;
use chrono::{DateTime, Utc};
use semver::{BuildMetadata, Op, Version, VersionReq};
use serde::de::{Deserialize, DeserializeOwned, Deserializer, Unexpected, Visitor};
use serde_derive::{Deserialize, Serialize};
use std::borrow::Borrow;
use std::cmp::Ordering;
use std::collections::BTreeMap as Map;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::str::FromStr;

/// Primary key of **versions.csv**.
#[derive(Serialize, Deserialize, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
#[serde(transparent)]
#[cfg_attr(not(doc), repr(transparent))]
pub struct VersionId(pub u32);

/// One row of **versions.csv**.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Row {
    /// PRIMARY KEY
    pub id: VersionId,
    pub crate_id: CrateId,
    pub num: Version,
    pub updated_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub downloads: u64,
    pub features: Map<String, Vec<String>>,
    pub yanked: bool,
    pub license: String,
    pub crate_size: Option<u64>,
    pub published_by: Option<UserId>,
    pub tar_sha256: [u8; 32],
    pub links: Option<String>,
    pub rust_version: Option<Version>,
    pub has_lib: bool,
    pub bin_names: Vec<String>,
    pub edition: Option<u16>,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub documentation: Option<String>,
    pub repository: Option<String>,
    pub categories: Vec<String>,
    pub keywords: Vec<String>,
    pub trustpub_data: Option<TrustpubData>,
    pub linecounts: Option<Linecounts>,
    pub zip_sha256: Option<[u8; 32]>,
    pub zip_json_sha256: Option<[u8; 32]>,
    pub notable_files: Option<NotableFilesAnalysis>,
}

impl<'de> Deserialize<'de> for Row {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Row {
            id: VersionId,
            crate_id: CrateId,
            #[serde(deserialize_with = "version")]
            num: Version,
            #[serde(default)]
            #[allow(dead_code)]
            num_no_build: IgnoredStr,
            #[serde(deserialize_with = "crate::datetime::de")]
            updated_at: DateTime<Utc>,
            #[serde(deserialize_with = "crate::datetime::de")]
            created_at: DateTime<Utc>,
            downloads: u64,
            #[serde(deserialize_with = "features_map")]
            features: Map<String, Vec<String>>,
            #[serde(deserialize_with = "crate::bool::de")]
            yanked: bool,
            license: String,
            crate_size: Option<u64>,
            published_by: Option<UserId>,
            #[serde(deserialize_with = "sha256")]
            tar_sha256: [u8; 32],
            #[serde(default)]
            links: Option<String>,
            #[serde(default, deserialize_with = "rust_version")]
            rust_version: Option<Version>,
            #[serde(default, deserialize_with = "has_lib")]
            has_lib: bool,
            #[serde(default, deserialize_with = "bin_names")]
            bin_names: Vec<String>,
            edition: Option<u16>,
            description: Option<String>,
            homepage: Option<String>,
            documentation: Option<String>,
            repository: Option<String>,
            #[serde(default, deserialize_with = "categories")]
            categories: Vec<String>,
            #[serde(default, deserialize_with = "keywords")]
            keywords: Vec<String>,
            #[serde(deserialize_with = "trustpub_data")]
            trustpub_data: Option<TrustpubData>,
            #[serde(deserialize_with = "linecounts")]
            linecounts: Option<Linecounts>,
            #[serde(deserialize_with = "nullable_sha256", default)]
            zip_sha256: Option<[u8; 32]>,
            #[serde(deserialize_with = "nullable_sha256", default)]
            zip_json_sha256: Option<[u8; 32]>,
            #[serde(deserialize_with = "notable_files")]
            notable_files: Option<NotableFilesAnalysis>,
        }

        let Row {
            id,
            crate_id,
            num,
            num_no_build: _,
            updated_at,
            created_at,
            downloads,
            features,
            yanked,
            license,
            crate_size,
            published_by,
            tar_sha256,
            links,
            rust_version,
            has_lib,
            bin_names,
            edition,
            description,
            homepage,
            documentation,
            repository,
            categories,
            keywords,
            trustpub_data,
            linecounts,
            zip_sha256,
            zip_json_sha256,
            notable_files,
        } = Row::deserialize(deserializer)?;
        Ok(Self {
            id,
            crate_id,
            num,
            updated_at,
            created_at,
            downloads,
            features,
            yanked,
            license,
            crate_size,
            published_by,
            tar_sha256,
            links,
            rust_version,
            has_lib,
            bin_names,
            edition,
            description,
            homepage,
            documentation,
            repository,
            categories,
            keywords,
            trustpub_data,
            linecounts,
            zip_sha256,
            zip_json_sha256,
            notable_files,
        })
    }
}

impl Ord for Row {
    fn cmp(&self, other: &Self) -> Ordering {
        VersionId::cmp(&self.id, &other.id)
    }
}

impl PartialOrd for Row {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Row {}

impl PartialEq for Row {
    fn eq(&self, other: &Self) -> bool {
        VersionId::eq(&self.id, &other.id)
    }
}

impl Hash for Row {
    fn hash<H: Hasher>(&self, state: &mut H) {
        VersionId::hash(&self.id, state);
    }
}

impl Borrow<VersionId> for Row {
    fn borrow(&self) -> &VersionId {
        &self.id
    }
}

fn compat(string: &str) -> Option<Version> {
    let deprecated = match string {
        "0.0.1-001" => "0.0.1-1",
        "0.3.0-alpha.01" => "0.3.0-alpha.1",
        "0.4.0-alpha.00" => "0.4.0-alpha.0",
        "0.4.0-alpha.01" => "0.4.0-alpha.1",
        _ => return None,
    };
    Some(deprecated.parse().unwrap())
}

struct VersionVisitor;

impl<'de> Visitor<'de> for VersionVisitor {
    type Value = Version;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("semver version")
    }

    fn visit_str<E>(self, string: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        match string.parse() {
            Ok(version) => Ok(version),
            Err(err) => {
                if let Some(version) = compat(string) {
                    Ok(version)
                } else {
                    Err(serde::de::Error::custom(format_args!(
                        "{}: {}",
                        err, string,
                    )))
                }
            }
        }
    }
}

fn version<'de, D>(deserializer: D) -> Result<Version, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_str(VersionVisitor)
}

struct JsonVisitor<T> {
    expecting: &'static str,
    ty: PhantomData<T>,
}

impl<T> JsonVisitor<T> {
    fn new(expecting: &'static str) -> Self {
        JsonVisitor {
            expecting,
            ty: PhantomData,
        }
    }
}

impl<'de, T> Visitor<'de> for JsonVisitor<T>
where
    T: DeserializeOwned,
{
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(self.expecting)
    }

    fn visit_str<E>(self, string: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        serde_json::from_str(string).map_err(serde::de::Error::custom)
    }
}

struct OptionalJsonVisitor<T> {
    expecting: &'static str,
    ty: PhantomData<T>,
}

impl<T> OptionalJsonVisitor<T> {
    fn new(expecting: &'static str) -> Self {
        OptionalJsonVisitor {
            expecting,
            ty: PhantomData,
        }
    }
}

impl<'de, T> Visitor<'de> for OptionalJsonVisitor<T>
where
    T: DeserializeOwned,
{
    type Value = Option<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(self.expecting)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(JsonVisitor::new(self.expecting))
            .map(Some)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        Ok(None)
    }
}

fn features_map<'de, D>(deserializer: D) -> Result<Map<String, Vec<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_str(JsonVisitor::new("features map"))
}

fn trustpub_data<'de, D>(deserializer: D) -> Result<Option<TrustpubData>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(OptionalJsonVisitor::new("trustpub_data object"))
}

fn linecounts<'de, D>(deserializer: D) -> Result<Option<Linecounts>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(OptionalJsonVisitor::new("linecounts object"))
}

fn notable_files<'de, D>(deserializer: D) -> Result<Option<NotableFilesAnalysis>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(OptionalJsonVisitor::new("notable_files object"))
}

struct Sha256Visitor;

impl<'de> Visitor<'de> for Sha256Visitor {
    type Value = [u8; 32];

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("checksum as 64-character hex string")
    }

    fn visit_str<E>(self, string: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        if let Some(bytes) = string.strip_prefix("\\x")
            && bytes.len() == 64
        {
            let mut sha256 = [0u8; 32];
            'parse: {
                for i in 0..32 {
                    match u8::from_str_radix(&bytes[i * 2..][..2], 16) {
                        Ok(byte) => sha256[i] = byte,
                        Err(_) => break 'parse,
                    }
                }
                return Ok(sha256);
            }
        }
        Err(E::invalid_value(Unexpected::Str(string), &self))
    }
}

fn sha256<'de, D>(deserializer: D) -> Result<[u8; 32], D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_str(Sha256Visitor)
}

struct NullableSha256Visitor;

impl<'de> Visitor<'de> for NullableSha256Visitor {
    type Value = Option<[u8; 32]>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("checksum as 64-character hex string")
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        sha256(deserializer).map(Some)
    }
}

fn nullable_sha256<'de, D>(deserializer: D) -> Result<Option<[u8; 32]>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(NullableSha256Visitor)
}

struct RustVersionVisitor;

impl<'de> Visitor<'de> for RustVersionVisitor {
    type Value = Option<Version>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a compiler version number")
    }

    fn visit_str<E>(self, string: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        match VersionReq::from_str(string) {
            Ok(mut req) if req.comparators.len() == 1 => {
                let req = req.comparators.pop().unwrap();
                if req.op == Op::Caret {
                    Ok(Some(Version {
                        major: req.major,
                        minor: req.minor.unwrap_or(0),
                        patch: req.patch.unwrap_or(0),
                        pre: req.pre,
                        build: BuildMetadata::EMPTY,
                    }))
                } else {
                    Ok(None)
                }
            }
            Ok(_) => Ok(None),
            Err(parse_error) => Err(E::custom(parse_error)),
        }
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(self)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        Ok(None)
    }
}

fn rust_version<'de, D>(deserializer: D) -> Result<Option<Version>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(RustVersionVisitor)
}

#[derive(Deserialize)]
#[serde(transparent)]
struct HasLib(#[serde(deserialize_with = "crate::bool::de")] bool);

fn has_lib<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    match Deserialize::deserialize(deserializer)? {
        Some(HasLib(has_lib)) => Ok(has_lib),
        None => Ok(false),
    }
}

fn bin_names<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    crate::set::optional(deserializer, "binary names set")
}

fn categories<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    crate::set::de(deserializer, "categories set")
}

fn keywords<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    crate::set::de(deserializer, "keywords set")
}

#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "provider", deny_unknown_fields)]
#[non_exhaustive]
pub enum TrustpubData {
    #[serde(rename = "github")]
    GitHub {
        /// Repository (e.g. "octo-org/octo-repo")
        repository: String,
        /// Workflow run ID
        run_id: String,
        /// SHA of the commit
        sha: String,
    },
    #[serde(rename = "gitlab")]
    GitLab {
        /// Project path (e.g. "rust-lang/cargo")
        project_path: String,
        /// Job ID
        job_id: String,
        /// SHA of the commit
        sha: String,
    },
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Linecounts {
    pub languages: Map<String, Language>,
    pub total_code_lines: u64,
    pub total_comment_lines: u64,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Language {
    pub files: u64,
    pub code_lines: u64,
    pub comment_lines: u64,
}

/// The stored outcome of package notable files analysis.
#[derive(Clone, Debug)]
pub enum NotableFilesAnalysis {
    /// Notable files analysis failed permanently.
    Error { status: ErrorStatus },
    /// Notable files analysis completed successfully.
    Success(NotableFiles),
}

/// The status stored for a failed notable files analysis.
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ErrorStatus {
    /// Notable files analysis failed permanently.
    Error,
}

/// Notable files of a package, like its build script, targets, README, and
/// changelog.
#[derive(Clone, Debug)]
pub struct NotableFiles {
    /// The package build script.
    pub build: Option<SourceFile>,
    /// The package library target, if declared or inferred.
    pub lib: Option<LibraryMetadata>,
    /// The package binary targets.
    pub bins: Vec<BinaryMetadata>,
    /// The package README, if declared or detected.
    pub readme: Option<SourceFile>,
    /// The package changelog, if detected.
    pub changelog: Option<SourceFile>,
}

/// Metadata describing a package source file.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SourceFile {
    /// The path relative to the package root.
    ///
    /// If `exists` is `false`, the path may contain `..` or be absolute.
    pub path: String,
    /// Whether the file is present in the package source inventory.
    #[serde(default = "default_true")]
    pub exists: bool,
}

/// Metadata describing a library target.
#[derive(Clone, Debug)]
pub struct LibraryMetadata {
    /// The library source file.
    pub source: SourceFile,
    /// The target name used by Cargo.
    pub name: String,
    /// Whether the library is a procedural macro.
    pub is_proc_macro: bool,
}

/// Metadata describing a binary target.
#[derive(Clone, Debug)]
pub struct BinaryMetadata {
    /// The binary source file.
    pub source: SourceFile,
    /// The target name used by Cargo.
    pub name: String,
}

fn default_true() -> bool {
    true
}

impl<'de> Deserialize<'de> for NotableFilesAnalysis {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct NotableFilesAnalysis {
            status: Option<ErrorStatus>,
            build: Option<SourceFile>,
            lib: Option<LibraryMetadata>,
            #[serde(default)]
            bins: Vec<BinaryMetadata>,
            readme: Option<SourceFile>,
            changelog: Option<SourceFile>,
        }

        match NotableFilesAnalysis::deserialize(deserializer)? {
            NotableFilesAnalysis {
                status: Some(status),
                ..
            } => Ok(Self::Error { status }),
            NotableFilesAnalysis {
                status: None,
                build,
                lib,
                bins,
                readme,
                changelog,
            } => Ok(Self::Success(NotableFiles {
                build,
                lib,
                bins,
                readme,
                changelog,
            })),
        }
    }
}

impl<'de> Deserialize<'de> for LibraryMetadata {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct LibraryMetadata {
            path: String,
            #[serde(default = "default_true")]
            exists: bool,
            name: String,
            #[serde(default)]
            is_proc_macro: bool,
        }

        let LibraryMetadata {
            path,
            exists,
            name,
            is_proc_macro,
        } = LibraryMetadata::deserialize(deserializer)?;
        Ok(Self {
            source: SourceFile { path, exists },
            name,
            is_proc_macro,
        })
    }
}

impl<'de> Deserialize<'de> for BinaryMetadata {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct BinaryMetadata {
            path: String,
            #[serde(default = "default_true")]
            exists: bool,
            name: String,
        }

        let BinaryMetadata { path, exists, name } = BinaryMetadata::deserialize(deserializer)?;
        Ok(Self {
            source: SourceFile { path, exists },
            name,
        })
    }
}
