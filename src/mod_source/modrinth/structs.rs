use serde::{Deserialize, Serialize};

use crate::{
  config::mod_index::ReleaseType,
  mod_source::{modrinth::tags::ModrinthAdvancedExclusions, shared::License},
  software::McVersion,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct VersionFile {
  pub game_versions: Vec<String>,
  pub loaders: Vec<String>,

  #[serde(rename(deserialize = "id"))]
  pub version_id: String,

  pub project_id: String,
  pub dependencies: Vec<Deps>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Deps {
  pub version_id: Option<String>,
  pub project_id: Option<String>,
  pub file_name: Option<String>,
  pub dependency_type: DepsType,
}

#[derive(
  Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum DepsType {
  #[serde(rename(deserialize = "required", serialize = "required"))]
  Required,
  #[serde(rename(deserialize = "optional", serialize = "optional"))]
  Optional,
  #[serde(rename(deserialize = "incompatible", serialize = "incompatible"))]
  Incompatible,
  #[serde(rename(deserialize = "embedded", serialize = "embedded"))]
  Embedded,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UpdateRequest {
  pub downloads: u64,
  pub date_published: String,
  pub author_id: String,
  pub project_id: String,
  #[serde(rename(deserialize = "id", serialize = "id"))]
  pub version_id: String,
  pub loaders: Vec<String>,
  pub game_versions: Vec<McVersion>,
  pub changelog: String,
  pub version_number: String,
  #[serde(rename(deserialize = "name", serialize = "name"))]
  pub version_name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UpdateResponse {}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UserInfo {
  pub username: String,
  pub name: Option<String>,
  pub role: ModrinthUserRole,
  pub avatar_url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthUserRole {
  #[serde(rename(deserialize = "admin", serialize = "admin"))]
  Admin,
  #[serde(rename(deserialize = "moderator", serialize = "moderator"))]
  Moderator,
  #[serde(rename(deserialize = "developer", serialize = "developer"))]
  Developer,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Project {
  /// The ID of the project, encoded as a base62 string
  pub id: String,
  /// The ID of the team that has ownership of this project
  pub team: String,
  /// The title or name of the project
  pub title: String,
  /// A short sentence summarizing the project, no more than a sentence or two.
  pub description: String,
  /// A long form description of the project
  pub body: String,
  /// The status of the project
  pub status: ProjectStatus,
  /// The project type of the project
  pub project_type: ProjectType,
  // Further Work needs to be done as categories also give for ex. modloader
  // /// A list of additional categories that the project also has. These are supplementary to the featured categories, and does not include them again.
  // pub categories: Vec<ModrinthCategory>,
  // pub additional_categories: Vec<ModrinthCategory>,
  /// All the environments that versions of this project support. Not in any particular order, we recommend using the environment information on a version instead
  pub environment: Vec<ModrinthEnvironment>,
  /// A list of all of the game versions supported by the project
  pub game_versions: Vec<String>,
  /// A list of all of the loaders supported by the project. These vary based on project type.
  // TODO: Prase into right enum
  pub loaders: Vec<String>,
  /// A list of the version IDs of the project
  pub versions: Vec<String>,
  /// The license of the project
  pub license: License,
  /// The date the project was created
  pub published: String,
  /// The date the latest version of the project was created
  pub updated: String,
  /// The total number of downloads of the project
  pub downloads: u64,
  followers: u64,
  // It's a tui app
  // gallery: Gallery

  // We don't need the moderation thread or monetization_status
  // thread_id
  // monetization_status
  /// The slug of a project, used for vanity URLs. Regex: ^[\w!@$()`.+,"\-']{3,64}$
  pub slug: Option<String>,
  /// The ID of the organization that owns this project
  pub organization: Option<String>,
  ///The requested status when submitting for review or scheduling the project for release. Approved status refers to “Public” visibility
  pub requested_status: ProjectStatus,
  /// The date the project was first published
  pub approved: Option<String>,
  /// The date the project’s status was submitted to moderators for review
  pub queued: Option<String>,
  // It's a tui app
  // icon_url
  // raw_icon_url
  ///The RGB color of the project, automatically generated from the project icon
  pub color: Option<u64>,
  /// An optional link to where to submit bugs or issues with the project
  pub issues_url: Option<String>,
  /// An optional link to the source code of the project
  pub source_url: Option<String>,
  /// An optional link to the project’s wiki page or other relevant information
  pub wiki_url: Option<String>,
  /// An optional invite link to the project’s discord.
  pub discord_url: Option<String>,
  /// A list of donation links for the project
  pub donation_urls: Option<Vec<DonationOptions>>,

  #[deprecated]
  pub client_side: Supported,
  #[deprecated]
  pub server_side: Supported,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct DonationOptions {
  pub id: String,
  pub platform: String,
  pub url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, Default)]
pub enum Supported {
  #[serde(rename(deserialize = "required", serialize = "required"))]
  Required,
  #[serde(rename(deserialize = "optional", serialize = "optional"))]
  Optional,
  #[serde(rename(deserialize = "unsupported", serialize = "unsupported"))]
  Unsupported,
  #[serde(rename(deserialize = "unknown", serialize = "unknown"))]
  #[default]
  Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ProjectStatus {
  #[serde(rename(deserialize = "approved", serialize = "approved"))]
  Approved,
  #[serde(rename(deserialize = "archived", serialize = "archived"))]
  Archived,
  #[serde(rename(deserialize = "rejected", serialize = "rejected"))]
  Rejected,
  #[serde(rename(deserialize = "draft", serialize = "draft"))]
  Draft,
  #[serde(rename(deserialize = "unlisted", serialize = "unlisted"))]
  Unlisted,
  #[serde(rename(deserialize = "processing", serialize = "processing"))]
  Processing,
  #[serde(rename(deserialize = "withheld", serialize = "withheld"))]
  Withheld,
  #[serde(rename(deserialize = "scheduled", serialize = "scheduled"))]
  Scheduled,
  #[serde(rename(deserialize = "private", serialize = "private"))]
  Private,
  #[serde(rename(deserialize = "unknown", serialize = "unknown"))]
  Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ProjectType {
  #[serde(rename(deserialize = "mod", serialize = "mod"))]
  Mod,
  #[serde(rename(deserialize = "modpack", serialize = "modpack"))]
  Modpack,
  #[serde(rename(deserialize = "resourcepack", serialize = "resourcepack"))]
  Resourcepack,
  #[serde(rename(deserialize = "shader", serialize = "shader"))]
  Shader,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthEnvironment {
  #[serde(rename(deserialize = "client_and_server", serialize = "client_and_server"))]
  ClientAnOerver,
  #[serde(rename(deserialize = "client_only", serialize = "client_only"))]
  ClientOnly,
  #[serde(rename(
    deserialize = "client_only_server_optional",
    serialize = "client_only_server_optional"
  ))]
  ClientOnlyServerOptional,
  #[serde(rename(deserialize = "singleplayer_only", serialize = "singleplayer_only"))]
  SingleplayerOnly,
  #[serde(rename(deserialize = "server_only", serialize = "server_only"))]
  ServerOnly,
  #[serde(rename(
    deserialize = "server_only_client_optional",
    serialize = "server_only_client_optional"
  ))]
  ServerOnlyClientOptional,
  #[serde(rename(
    deserialize = "dedicated_server_only",
    serialize = "dedicated_server_only"
  ))]
  DedicatedServerOnly,
  #[serde(rename(deserialize = "client_or_server", serialize = "client_or_server"))]
  ClientOrServer,
  #[serde(rename(
    deserialize = "client_or_server_prefers_both",
    serialize = "client_or_server_prefers_both"
  ))]
  ClientOrServerPrefersBoth,
  #[serde(rename(deserialize = "unknown", serialize = "unknown"))]
  Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct SearchResult {
  pub hits: Vec<SearchHit>,
  pub offset: u64,
  pub limit: u64,
  pub total_hits: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct SearchHit {
  pub project_id: String,
  pub project_type: ProjectType,
  pub all_project_types: Vec<AllProjectTypes>,
  pub title: String,
  pub description: String,
  pub author: String,
  pub categories: Vec<String>,
  pub display_categories: Vec<String>,
  pub versions: Vec<String>,
  pub downloads: u64,
  pub follows: u64,
  // icon_url: String
  pub date_created: String,
  pub date_modified: String,
  pub latest_version: String,
  pub license: String,
  pub environment: Vec<ModrinthEnvironment>,
  pub disclosure_types: Vec<ModrinthAdvancedExclusions>,
  // gallery: Vec<String>,
  pub slug: Option<String>,
  pub author_id: Option<String>,
  pub organization: Option<String>,
  pub organization_id: Option<String>,
  // pub featured_gallery: Option<String>,
  pub color: u64,
  #[deprecated]
  pub client_side: Supported,
  #[deprecated]
  pub server_side: Supported,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum AllProjectTypes {
  #[serde(rename(deserialize = "mod", serialize = "mod"))]
  Mod,
  #[serde(rename(deserialize = "resourcepack", serialize = "resourcepack"))]
  Resourcepack,
  #[serde(rename(deserialize = "datapack", serialize = "datapack"))]
  Datapack,
  #[serde(rename(deserialize = "shader", serialize = "shader"))]
  Shader,
  #[serde(rename(deserialize = "modpack", serialize = "modpack"))]
  Modpack,
  #[serde(rename(deserialize = "plugin", serialize = "plugin"))]
  Plugin,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Facets {}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct ModrinthVersionInfo {
  pub name: String,
  pub version_number: String,
  pub changelog: Option<String>,
  pub dependencies: Vec<Deps>,
  pub game_versions: Vec<String>,
  pub version_type: ReleaseType,
  pub loaders: Vec<String>,
  pub featured: bool,
  pub status: VersionStatus,
  pub requested_status: Option<RequestedStatus>,
  pub id: String,
  pub project_id: String,
  pub author_id: String,
  pub date_published: String,
  pub downloads: u64,
  pub changelog_url: Option<String>,
  pub environment: ModrinthEnvironment,
  pub files: Vec<VersionInfoFile>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum RequestedStatus {
  #[serde(rename(deserialize = "listed", serialize = "listed"))]
  Listed,
  #[serde(rename(deserialize = "archived", serialize = "archived"))]
  Archived,
  #[serde(rename(deserialize = "draft", serialize = "draft"))]
  Draft,
  #[serde(rename(deserialize = "unlisted", serialize = "unlisted"))]
  Unlisted,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum VersionStatus {
  #[serde(rename(deserialize = "listed", serialize = "listed"))]
  Listed,
  #[serde(rename(deserialize = "archived", serialize = "archived"))]
  Archived,
  #[serde(rename(deserialize = "draft", serialize = "draft"))]
  Draft,
  #[serde(rename(deserialize = "unlisted", serialize = "unlisted"))]
  Unlisted,
  #[serde(rename(deserialize = "scheduled", serialize = "scheduled"))]
  Scheduled,
  #[serde(rename(deserialize = "unknown", serialize = "unknown"))]
  Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct VersionInfoFile {
  pub hashes: Hashes,
  pub url: String,
  pub filename: String,
  pub primary: bool,
  pub file_type: Option<ModrinthFileType>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Hashes {
  sha1: String,
  sha512: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthFileType {
  #[serde(rename(
    deserialize = "optional-resource-pack",
    serialize = "optional-resource-pack"
  ))]
  OptionalResourcePack,
  #[serde(rename(deserialize = "sources-jar", serialize = "sources-jar"))]
  SourcesJar,
  #[serde(rename(deserialize = "dev-jar", serialize = "dev-jar"))]
  DevJar,
  #[serde(rename(deserialize = "javadoc-jar", serialize = "javadoc-jar"))]
  JavadocJar,
  #[serde(rename(deserialize = "unknown", serialize = "unknown"))]
  Unknown,
  #[serde(rename(deserialize = "signature", serialize = "signature"))]
  Signature,
}
