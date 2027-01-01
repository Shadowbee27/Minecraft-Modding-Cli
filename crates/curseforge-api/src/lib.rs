#[allow(unused_imports)]
pub use progenitor_client::{ByteStream, ClientInfo, Error, ResponseValue};
#[allow(unused_imports)]
use progenitor_client::{
    encode_path, ClientHooks, OperationInfo, QueryParam, RequestBuilderExt,
};
/// Items consumers will typically use such as the Client.
pub mod prelude {
    pub use self::super::Client;
}
/// Types used as operation parameters and responses.
#[allow(clippy::all)]
pub mod types {
    ///`Category`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct Category {
        #[serde(
            rename = "classId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub class_id: ::std::option::Option<i32>,
        #[serde(
            rename = "dateModified",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub date_modified: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "displayIndex",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub display_index: ::std::option::Option<i32>,
        #[serde(
            rename = "gameId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_id: ::std::option::Option<i32>,
        #[serde(
            rename = "iconUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub icon_url: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "isClass",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub is_class: ::std::option::Option<bool>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "parentCategoryId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub parent_category_id: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub url: ::std::option::Option<::std::string::String>,
    }
    impl Category {
        pub fn builder() -> builder::Category {
            Default::default()
        }
    }
    ///`FeaturedModsResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FeaturedModsResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub featured: ::std::vec::Vec<Mod>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub popular: ::std::vec::Vec<Mod>,
        #[serde(
            rename = "recentlyUpdated",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub recently_updated: ::std::vec::Vec<Mod>,
    }
    impl FeaturedModsResponse {
        pub fn builder() -> builder::FeaturedModsResponse {
            Default::default()
        }
    }
    ///`File`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct File {
        #[serde(
            rename = "alternateFileId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub alternate_file_id: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub dependencies: ::std::vec::Vec<FileDependency>,
        #[serde(
            rename = "displayName",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub display_name: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "downloadCount",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub download_count: ::std::option::Option<i64>,
        #[serde(
            rename = "downloadUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub download_url: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "earlyAccessEndDate",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub early_access_end_date: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "exposeAsAlternative",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub expose_as_alternative: ::std::option::Option<bool>,
        #[serde(
            rename = "fileDate",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub file_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(
            rename = "fileFingerprint",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub file_fingerprint: ::std::option::Option<i64>,
        #[serde(
            rename = "fileLength",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub file_length: ::std::option::Option<i64>,
        #[serde(
            rename = "fileName",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub file_name: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "fileSizeOnDisk",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub file_size_on_disk: ::std::option::Option<i64>,
        #[serde(
            rename = "fileStatus",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub file_status: ::std::option::Option<FileStatus>,
        #[serde(
            rename = "gameId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_id: ::std::option::Option<i32>,
        #[serde(
            rename = "gameVersions",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub game_versions: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub hashes: ::std::vec::Vec<FileHash>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "isAvailable",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub is_available: ::std::option::Option<bool>,
        #[serde(
            rename = "isEarlyAccessContent",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub is_early_access_content: ::std::option::Option<bool>,
        #[serde(
            rename = "isServerPack",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub is_server_pack: ::std::option::Option<bool>,
        #[serde(
            rename = "modId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mod_id: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub modules: ::std::vec::Vec<FileModule>,
        #[serde(
            rename = "parentProjectFileId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub parent_project_file_id: ::std::option::Option<i32>,
        #[serde(
            rename = "releaseType",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub release_type: ::std::option::Option<FileReleaseType>,
        #[serde(
            rename = "serverPackFileId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub server_pack_file_id: ::std::option::Option<i32>,
        #[serde(
            rename = "sortableGameVersions",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub sortable_game_versions: ::std::vec::Vec<SortableGameVersion>,
    }
    impl File {
        pub fn builder() -> builder::File {
            Default::default()
        }
    }
    ///`FileDependency`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FileDependency {
        #[serde(
            rename = "modId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mod_id: ::std::option::Option<i32>,
        #[serde(
            rename = "relationType",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub relation_type: ::std::option::Option<FileRelationType>,
    }
    impl FileDependency {
        pub fn builder() -> builder::FileDependency {
            Default::default()
        }
    }
    ///`FileHash`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FileHash {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub algo: ::std::option::Option<HashAlgo>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }
    impl FileHash {
        pub fn builder() -> builder::FileHash {
            Default::default()
        }
    }
    ///`FileIndex`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FileIndex {
        #[serde(
            rename = "fileId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub file_id: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub filename: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "gameVersion",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "gameVersionTypeId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_type_id: ::std::option::Option<i32>,
        #[serde(
            rename = "modLoader",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mod_loader: ::std::option::Option<ModLoaderType>,
        #[serde(
            rename = "releaseType",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub release_type: ::std::option::Option<FileReleaseType>,
    }
    impl FileIndex {
        pub fn builder() -> builder::FileIndex {
            Default::default()
        }
    }
    ///`FileModule`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FileModule {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub fingerprint: ::std::option::Option<i64>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
    }
    impl FileModule {
        pub fn builder() -> builder::FileModule {
            Default::default()
        }
    }
    ///1=EmbeddedLibrary, 2=Dependency, 3=Incompatible, 4=Include, 5=Tool, 6=Required, 7=OptionalDependency, 8=Weakly, 9=Conflicts
    #[derive(::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FileRelationType(i32);
    impl ::std::ops::Deref for FileRelationType {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }
    impl ::std::convert::From<FileRelationType> for i32 {
        fn from(value: FileRelationType) -> Self {
            value.0
        }
    }
    impl ::std::str::FromStr for FileRelationType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value
                .parse::<i32>()
                .map_err(|e| ::std::string::ToString::to_string(&e).into())
                .and_then(Self::try_from)
        }
    }
    impl ::std::convert::TryFrom<i32> for FileRelationType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: i32,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![1_i32, 2_i32, 3_i32, 4_i32, 5_i32, 6_i32, 7_i32, 8_i32, 9_i32]
                .contains(&value)
            {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }
    impl<'de> ::serde::Deserialize<'de> for FileRelationType {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
        }
    }
    ///1=Release, 2=Beta, 3=Alpha
    #[derive(::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FileReleaseType(i32);
    impl ::std::ops::Deref for FileReleaseType {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }
    impl ::std::convert::From<FileReleaseType> for i32 {
        fn from(value: FileReleaseType) -> Self {
            value.0
        }
    }
    impl ::std::str::FromStr for FileReleaseType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value
                .parse::<i32>()
                .map_err(|e| ::std::string::ToString::to_string(&e).into())
                .and_then(Self::try_from)
        }
    }
    impl ::std::convert::TryFrom<i32> for FileReleaseType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: i32,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![1_i32, 2_i32, 3_i32].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }
    impl<'de> ::serde::Deserialize<'de> for FileReleaseType {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
        }
    }
    ///1=Approved, 2=Rejected, 3=Pending, 4=Inactive, 5=Sanitized, 6=Archived, 7=Testing, 8=Uncertain, 9=Legacy
    #[derive(::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FileStatus(i32);
    impl ::std::ops::Deref for FileStatus {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }
    impl ::std::convert::From<FileStatus> for i32 {
        fn from(value: FileStatus) -> Self {
            value.0
        }
    }
    impl ::std::str::FromStr for FileStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value
                .parse::<i32>()
                .map_err(|e| ::std::string::ToString::to_string(&e).into())
                .and_then(Self::try_from)
        }
    }
    impl ::std::convert::TryFrom<i32> for FileStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: i32,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![1_i32, 2_i32, 3_i32, 4_i32, 5_i32, 6_i32, 7_i32, 8_i32, 9_i32]
                .contains(&value)
            {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }
    impl<'de> ::serde::Deserialize<'de> for FileStatus {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
        }
    }
    ///`FingerprintFuzzyMatch`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FingerprintFuzzyMatch {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub file: ::std::option::Option<File>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub fingerprints: ::std::vec::Vec<i64>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "latestFiles",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub latest_files: ::std::vec::Vec<File>,
    }
    impl FingerprintFuzzyMatch {
        pub fn builder() -> builder::FingerprintFuzzyMatch {
            Default::default()
        }
    }
    ///`FingerprintFuzzyMatchResult`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FingerprintFuzzyMatchResult {
        #[serde(
            rename = "fuzzyMatches",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub fuzzy_matches: ::std::vec::Vec<FingerprintFuzzyMatch>,
    }
    impl FingerprintFuzzyMatchResult {
        pub fn builder() -> builder::FingerprintFuzzyMatchResult {
            Default::default()
        }
    }
    ///`FingerprintMatch`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FingerprintMatch {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub file: ::std::option::Option<File>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "latestFiles",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub latest_files: ::std::vec::Vec<File>,
    }
    impl FingerprintMatch {
        pub fn builder() -> builder::FingerprintMatch {
            Default::default()
        }
    }
    ///`FingerprintsMatchesResult`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FingerprintsMatchesResult {
        #[serde(
            rename = "exactFingerprints",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub exact_fingerprints: ::std::vec::Vec<i64>,
        #[serde(
            rename = "exactMatches",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub exact_matches: ::std::vec::Vec<FingerprintMatch>,
        #[serde(
            rename = "installedFingerprints",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub installed_fingerprints: ::std::vec::Vec<i64>,
        #[serde(
            rename = "isCacheBuilt",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub is_cache_built: ::std::option::Option<bool>,
        #[serde(
            rename = "partialMatchFingerprints",
            default,
            skip_serializing_if = "::serde_json::Map::is_empty"
        )]
        pub partial_match_fingerprints: ::serde_json::Map<
            ::std::string::String,
            ::serde_json::Value,
        >,
        #[serde(
            rename = "partialMatches",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub partial_matches: ::std::vec::Vec<FingerprintMatch>,
        #[serde(
            rename = "unmatchedFingerprints",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub unmatched_fingerprints: ::std::vec::Vec<i64>,
    }
    impl FingerprintsMatchesResult {
        pub fn builder() -> builder::FingerprintsMatchesResult {
            Default::default()
        }
    }
    ///`FolderFingerprint`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct FolderFingerprint {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub fingerprints: ::std::vec::Vec<i64>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub foldername: ::std::option::Option<::std::string::String>,
    }
    impl FolderFingerprint {
        pub fn builder() -> builder::FolderFingerprint {
            Default::default()
        }
    }
    ///`Game`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct Game {
        #[serde(
            rename = "apiStatus",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub api_status: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub assets: ::std::option::Option<GameAssets>,
        #[serde(
            rename = "dateModified",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub date_modified: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<i32>,
    }
    impl Game {
        pub fn builder() -> builder::Game {
            Default::default()
        }
    }
    ///`GameAssets`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GameAssets {
        #[serde(
            rename = "coverUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub cover_url: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "iconUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub icon_url: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "tileUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub tile_url: ::std::option::Option<::std::string::String>,
    }
    impl GameAssets {
        pub fn builder() -> builder::GameAssets {
            Default::default()
        }
    }
    ///`GameVersion`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GameVersion {
        #[serde(rename = "type", skip_serializing_if = "::std::option::Option::is_none")]
        pub type_: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub versions: ::std::vec::Vec<::std::string::String>,
    }
    impl GameVersion {
        pub fn builder() -> builder::GameVersion {
            Default::default()
        }
    }
    ///1=Approved, 2=Deleted, 3=New
    #[derive(::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct GameVersionStatus(i32);
    impl ::std::ops::Deref for GameVersionStatus {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }
    impl ::std::convert::From<GameVersionStatus> for i32 {
        fn from(value: GameVersionStatus) -> Self {
            value.0
        }
    }
    impl ::std::str::FromStr for GameVersionStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value
                .parse::<i32>()
                .map_err(|e| ::std::string::ToString::to_string(&e).into())
                .and_then(Self::try_from)
        }
    }
    impl ::std::convert::TryFrom<i32> for GameVersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: i32,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![1_i32, 2_i32, 3_i32].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }
    impl<'de> ::serde::Deserialize<'de> for GameVersionStatus {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
        }
    }
    ///`GameVersionType`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GameVersionType {
        #[serde(
            rename = "gameId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_id: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "isSyncable",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub is_syncable: ::std::option::Option<bool>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<GameVersionTypeStatus>,
    }
    impl GameVersionType {
        pub fn builder() -> builder::GameVersionType {
            Default::default()
        }
    }
    ///1=Normal, 2=Snapshot
    #[derive(::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct GameVersionTypeStatus(i32);
    impl ::std::ops::Deref for GameVersionTypeStatus {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }
    impl ::std::convert::From<GameVersionTypeStatus> for i32 {
        fn from(value: GameVersionTypeStatus) -> Self {
            value.0
        }
    }
    impl ::std::str::FromStr for GameVersionTypeStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value
                .parse::<i32>()
                .map_err(|e| ::std::string::ToString::to_string(&e).into())
                .and_then(Self::try_from)
        }
    }
    impl ::std::convert::TryFrom<i32> for GameVersionTypeStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: i32,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![1_i32, 2_i32].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }
    impl<'de> ::serde::Deserialize<'de> for GameVersionTypeStatus {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
        }
    }
    ///Enhanced game versions response (V2).
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GameVersionsByType2 {
        #[serde(rename = "type", skip_serializing_if = "::std::option::Option::is_none")]
        pub type_: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub versions: ::std::vec::Vec<::std::string::String>,
    }
    impl GameVersionsByType2 {
        pub fn builder() -> builder::GameVersionsByType2 {
            Default::default()
        }
    }
    ///`GetCategoriesResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetCategoriesResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<Category>,
    }
    impl GetCategoriesResponse {
        pub fn builder() -> builder::GetCategoriesResponse {
            Default::default()
        }
    }
    ///`GetFeaturedModsRequestBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GetFeaturedModsRequestBody {
        #[serde(
            rename = "excludedModIds",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub excluded_mod_ids: ::std::vec::Vec<i32>,
        #[serde(rename = "gameId")]
        pub game_id: i32,
        #[serde(
            rename = "gameVersionTypeId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_type_id: ::std::option::Option<i32>,
    }
    impl GetFeaturedModsRequestBody {
        pub fn builder() -> builder::GetFeaturedModsRequestBody {
            Default::default()
        }
    }
    ///`GetFeaturedModsResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetFeaturedModsResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<FeaturedModsResponse>,
    }
    impl GetFeaturedModsResponse {
        pub fn builder() -> builder::GetFeaturedModsResponse {
            Default::default()
        }
    }
    ///`GetFingerprintFuzzyMatchesResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetFingerprintFuzzyMatchesResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<FingerprintFuzzyMatchResult>,
    }
    impl GetFingerprintFuzzyMatchesResponse {
        pub fn builder() -> builder::GetFingerprintFuzzyMatchesResponse {
            Default::default()
        }
    }
    ///`GetFingerprintMatchesRequestBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GetFingerprintMatchesRequestBody {
        pub fingerprints: ::std::vec::Vec<i64>,
    }
    impl GetFingerprintMatchesRequestBody {
        pub fn builder() -> builder::GetFingerprintMatchesRequestBody {
            Default::default()
        }
    }
    ///`GetFingerprintMatchesResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetFingerprintMatchesResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<FingerprintsMatchesResult>,
    }
    impl GetFingerprintMatchesResponse {
        pub fn builder() -> builder::GetFingerprintMatchesResponse {
            Default::default()
        }
    }
    ///`GetFuzzyMatchesRequestBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GetFuzzyMatchesRequestBody {
        pub fingerprints: ::std::vec::Vec<FolderFingerprint>,
        #[serde(rename = "gameId")]
        pub game_id: i32,
    }
    impl GetFuzzyMatchesRequestBody {
        pub fn builder() -> builder::GetFuzzyMatchesRequestBody {
            Default::default()
        }
    }
    ///`GetGameResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetGameResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<Game>,
    }
    impl GetGameResponse {
        pub fn builder() -> builder::GetGameResponse {
            Default::default()
        }
    }
    ///`GetGamesResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetGamesResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<Game>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub pagination: ::std::option::Option<Pagination>,
    }
    impl GetGamesResponse {
        pub fn builder() -> builder::GetGamesResponse {
            Default::default()
        }
    }
    ///`GetMinecraftModLoadersResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetMinecraftModLoadersResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<MinecraftModLoaderIndex>,
    }
    impl GetMinecraftModLoadersResponse {
        pub fn builder() -> builder::GetMinecraftModLoadersResponse {
            Default::default()
        }
    }
    ///`GetMinecraftVersionsResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetMinecraftVersionsResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<MinecraftGameVersion>,
    }
    impl GetMinecraftVersionsResponse {
        pub fn builder() -> builder::GetMinecraftVersionsResponse {
            Default::default()
        }
    }
    ///`GetModDescriptionResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetModDescriptionResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<::std::string::String>,
    }
    impl GetModDescriptionResponse {
        pub fn builder() -> builder::GetModDescriptionResponse {
            Default::default()
        }
    }
    ///`GetModFileChangelogResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetModFileChangelogResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<::std::string::String>,
    }
    impl GetModFileChangelogResponse {
        pub fn builder() -> builder::GetModFileChangelogResponse {
            Default::default()
        }
    }
    ///`GetModFileDownloadUrlResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetModFileDownloadUrlResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<::std::string::String>,
    }
    impl GetModFileDownloadUrlResponse {
        pub fn builder() -> builder::GetModFileDownloadUrlResponse {
            Default::default()
        }
    }
    ///`GetModFileResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetModFileResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<File>,
    }
    impl GetModFileResponse {
        pub fn builder() -> builder::GetModFileResponse {
            Default::default()
        }
    }
    ///`GetModFilesRequestBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GetModFilesRequestBody {
        #[serde(rename = "fileIds")]
        pub file_ids: ::std::vec::Vec<i32>,
    }
    impl GetModFilesRequestBody {
        pub fn builder() -> builder::GetModFilesRequestBody {
            Default::default()
        }
    }
    ///`GetModFilesResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetModFilesResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<File>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub pagination: ::std::option::Option<Pagination>,
    }
    impl GetModFilesResponse {
        pub fn builder() -> builder::GetModFilesResponse {
            Default::default()
        }
    }
    ///`GetModResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetModResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<Mod>,
    }
    impl GetModResponse {
        pub fn builder() -> builder::GetModResponse {
            Default::default()
        }
    }
    ///`GetModsByIdsListRequestBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GetModsByIdsListRequestBody {
        #[serde(
            rename = "filterPcOnly",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub filter_pc_only: ::std::option::Option<bool>,
        #[serde(rename = "modIds")]
        pub mod_ids: ::std::vec::Vec<i32>,
    }
    impl GetModsByIdsListRequestBody {
        pub fn builder() -> builder::GetModsByIdsListRequestBody {
            Default::default()
        }
    }
    ///`GetModsResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetModsResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<Mod>,
    }
    impl GetModsResponse {
        pub fn builder() -> builder::GetModsResponse {
            Default::default()
        }
    }
    ///`GetSpecificMinecraftModLoaderResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetSpecificMinecraftModLoaderResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<MinecraftModLoaderVersion>,
    }
    impl GetSpecificMinecraftModLoaderResponse {
        pub fn builder() -> builder::GetSpecificMinecraftModLoaderResponse {
            Default::default()
        }
    }
    ///`GetSpecificMinecraftVersionResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetSpecificMinecraftVersionResponse {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<MinecraftGameVersion>,
    }
    impl GetSpecificMinecraftVersionResponse {
        pub fn builder() -> builder::GetSpecificMinecraftVersionResponse {
            Default::default()
        }
    }
    ///`GetVersionTypesResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetVersionTypesResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<GameVersionType>,
    }
    impl GetVersionTypesResponse {
        pub fn builder() -> builder::GetVersionTypesResponse {
            Default::default()
        }
    }
    ///`GetVersionsResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetVersionsResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<GameVersion>,
    }
    impl GetVersionsResponse {
        pub fn builder() -> builder::GetVersionsResponse {
            Default::default()
        }
    }
    ///`GetVersionsV2Response`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct GetVersionsV2Response {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<GameVersionsByType2>,
    }
    impl GetVersionsV2Response {
        pub fn builder() -> builder::GetVersionsV2Response {
            Default::default()
        }
    }
    ///1=Sha1, 2=Md5
    #[derive(::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HashAlgo(i32);
    impl ::std::ops::Deref for HashAlgo {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }
    impl ::std::convert::From<HashAlgo> for i32 {
        fn from(value: HashAlgo) -> Self {
            value.0
        }
    }
    impl ::std::str::FromStr for HashAlgo {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value
                .parse::<i32>()
                .map_err(|e| ::std::string::ToString::to_string(&e).into())
                .and_then(Self::try_from)
        }
    }
    impl ::std::convert::TryFrom<i32> for HashAlgo {
        type Error = self::error::ConversionError;
        fn try_from(
            value: i32,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![1_i32, 2_i32].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }
    impl<'de> ::serde::Deserialize<'de> for HashAlgo {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
        }
    }
    ///`MinecraftGameVersion`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct MinecraftGameVersion {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub approved: ::std::option::Option<bool>,
        #[serde(
            rename = "dateModified",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub date_modified: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "gameVersionId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_id: ::std::option::Option<i32>,
        #[serde(
            rename = "gameVersionStatus",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_status: ::std::option::Option<GameVersionStatus>,
        #[serde(
            rename = "gameVersionTypeId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_type_id: ::std::option::Option<i32>,
        #[serde(
            rename = "gameVersionTypeStatus",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_type_status: ::std::option::Option<GameVersionTypeStatus>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "jarDownloadUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub jar_download_url: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "jsonDownloadUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub json_download_url: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "versionString",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub version_string: ::std::option::Option<::std::string::String>,
    }
    impl MinecraftGameVersion {
        pub fn builder() -> builder::MinecraftGameVersion {
            Default::default()
        }
    }
    ///`MinecraftModLoaderIndex`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct MinecraftModLoaderIndex {
        #[serde(
            rename = "dateModified",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub date_modified: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "gameVersion",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub latest: ::std::option::Option<bool>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub recommended: ::std::option::Option<bool>,
        #[serde(rename = "type", skip_serializing_if = "::std::option::Option::is_none")]
        pub type_: ::std::option::Option<ModLoaderType>,
    }
    impl MinecraftModLoaderIndex {
        pub fn builder() -> builder::MinecraftModLoaderIndex {
            Default::default()
        }
    }
    ///`MinecraftModLoaderVersion`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct MinecraftModLoaderVersion {
        #[serde(
            rename = "additionalFilesJson",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub additional_files_json: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub approved: ::std::option::Option<bool>,
        #[serde(
            rename = "dateModified",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub date_modified: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "downloadUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub download_url: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub filename: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "forgeVersion",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub forge_version: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "gameVersionId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_id: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "installMethod",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub install_method: ::std::option::Option<i32>,
        #[serde(
            rename = "installProfileJson",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub install_profile_json: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub latest: ::std::option::Option<bool>,
        #[serde(
            rename = "librariesInstallLocation",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub libraries_install_location: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "mavenVersionString",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub maven_version_string: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "mcGameVersionId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mc_game_version_id: ::std::option::Option<i32>,
        #[serde(
            rename = "mcGameVersionStatus",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mc_game_version_status: ::std::option::Option<i32>,
        #[serde(
            rename = "mcGameVersionTypeId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mc_game_version_type_id: ::std::option::Option<i32>,
        #[serde(
            rename = "mcGameVersionTypeStatus",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mc_game_version_type_status: ::std::option::Option<i32>,
        #[serde(
            rename = "minecraftGameVersionId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub minecraft_game_version_id: ::std::option::Option<i32>,
        #[serde(
            rename = "minecraftVersion",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub minecraft_version: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "modLoaderGameVersionId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mod_loader_game_version_id: ::std::option::Option<i32>,
        #[serde(
            rename = "modLoaderGameVersionStatus",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mod_loader_game_version_status: ::std::option::Option<i32>,
        #[serde(
            rename = "modLoaderGameVersionTypeId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mod_loader_game_version_type_id: ::std::option::Option<i32>,
        #[serde(
            rename = "modLoaderGameVersionTypeStatus",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mod_loader_game_version_type_status: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub recommended: ::std::option::Option<bool>,
        #[serde(rename = "type", skip_serializing_if = "::std::option::Option::is_none")]
        pub type_: ::std::option::Option<ModLoaderType>,
        #[serde(
            rename = "versionJson",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub version_json: ::std::option::Option<::std::string::String>,
    }
    impl MinecraftModLoaderVersion {
        pub fn builder() -> builder::MinecraftModLoaderVersion {
            Default::default()
        }
    }
    ///`Mod`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct Mod {
        #[serde(
            rename = "allowModDistribution",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub allow_mod_distribution: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub authors: ::std::vec::Vec<ModAuthor>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub categories: ::std::vec::Vec<Category>,
        #[serde(
            rename = "classId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub class_id: ::std::option::Option<i32>,
        #[serde(
            rename = "dateCreated",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub date_created: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "dateModified",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub date_modified: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "dateReleased",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub date_released: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "downloadCount",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub download_count: ::std::option::Option<i64>,
        #[serde(
            rename = "gameId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_id: ::std::option::Option<i32>,
        #[serde(
            rename = "gamePopularityRank",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_popularity_rank: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "isAvailable",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub is_available: ::std::option::Option<bool>,
        #[serde(
            rename = "isFeatured",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub is_featured: ::std::option::Option<bool>,
        #[serde(
            rename = "latestEarlyAccessFilesIndexes",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub latest_early_access_files_indexes: ::std::vec::Vec<FileIndex>,
        #[serde(
            rename = "latestFiles",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub latest_files: ::std::vec::Vec<File>,
        #[serde(
            rename = "latestFilesIndexes",
            default,
            skip_serializing_if = "::std::vec::Vec::is_empty"
        )]
        pub latest_files_indexes: ::std::vec::Vec<FileIndex>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub links: ::std::option::Option<ModLinks>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub logo: ::std::option::Option<ModAsset>,
        #[serde(
            rename = "mainFileId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub main_file_id: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "primaryCategoryId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub primary_category_id: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub rating: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub screenshots: ::std::vec::Vec<ModAsset>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub summary: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "thumbsUpCount",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub thumbs_up_count: ::std::option::Option<i32>,
    }
    impl Mod {
        pub fn builder() -> builder::Mod {
            Default::default()
        }
    }
    ///`ModAsset`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ModAsset {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(
            rename = "modId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub mod_id: ::std::option::Option<i32>,
        #[serde(
            rename = "thumbnailUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub thumbnail_url: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub url: ::std::option::Option<::std::string::String>,
    }
    impl ModAsset {
        pub fn builder() -> builder::ModAsset {
            Default::default()
        }
    }
    ///`ModAuthor`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ModAuthor {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<i32>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub url: ::std::option::Option<::std::string::String>,
    }
    impl ModAuthor {
        pub fn builder() -> builder::ModAuthor {
            Default::default()
        }
    }
    ///`ModLinks`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ModLinks {
        #[serde(
            rename = "issuesUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub issues_url: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "sourceUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub source_url: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "websiteUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub website_url: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "wikiUrl",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub wiki_url: ::std::option::Option<::std::string::String>,
    }
    impl ModLinks {
        pub fn builder() -> builder::ModLinks {
            Default::default()
        }
    }
    ///0=Any, 1=Forge, 2=Cauldron, 3=LiteLoader, 4=Fabric, 5=Quilt, 6=NeoForge
    #[derive(::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ModLoaderType(i32);
    impl ::std::ops::Deref for ModLoaderType {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }
    impl ::std::convert::From<ModLoaderType> for i32 {
        fn from(value: ModLoaderType) -> Self {
            value.0
        }
    }
    impl ::std::str::FromStr for ModLoaderType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value
                .parse::<i32>()
                .map_err(|e| ::std::string::ToString::to_string(&e).into())
                .and_then(Self::try_from)
        }
    }
    impl ::std::convert::TryFrom<i32> for ModLoaderType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: i32,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![0_i32, 1_i32, 2_i32, 3_i32, 4_i32, 5_i32, 6_i32].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }
    impl<'de> ::serde::Deserialize<'de> for ModLoaderType {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
        }
    }
    ///1=Popularity, 2=LastUpdated, 3=Name, 4=Author, 5=TotalDownloads, 6=Category, 7=GameVersion, 8=Relevancy, 9=Downloads, 10=Rating, 11=FeaturedReleased, 12=CreatedDate
    #[derive(::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ModsSearchSortField(i32);
    impl ::std::ops::Deref for ModsSearchSortField {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }
    impl ::std::convert::From<ModsSearchSortField> for i32 {
        fn from(value: ModsSearchSortField) -> Self {
            value.0
        }
    }
    impl ::std::str::FromStr for ModsSearchSortField {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value
                .parse::<i32>()
                .map_err(|e| ::std::string::ToString::to_string(&e).into())
                .and_then(Self::try_from)
        }
    }
    impl ::std::convert::TryFrom<i32> for ModsSearchSortField {
        type Error = self::error::ConversionError;
        fn try_from(
            value: i32,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![
                1_i32, 2_i32, 3_i32, 4_i32, 5_i32, 6_i32, 7_i32, 8_i32, 9_i32, 10_i32,
                11_i32, 12_i32,
            ]
                .contains(&value)
            {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }
    impl<'de> ::serde::Deserialize<'de> for ModsSearchSortField {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
        }
    }
    ///`Pagination`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct Pagination {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub index: ::std::option::Option<i32>,
        #[serde(
            rename = "pageSize",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub page_size: ::std::option::Option<i32>,
        #[serde(
            rename = "resultCount",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub result_count: ::std::option::Option<i32>,
        #[serde(
            rename = "totalCount",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub total_count: ::std::option::Option<i32>,
    }
    impl Pagination {
        pub fn builder() -> builder::Pagination {
            Default::default()
        }
    }
    ///`SearchModsResponse`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct SearchModsResponse {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub data: ::std::vec::Vec<Mod>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub pagination: ::std::option::Option<Pagination>,
    }
    impl SearchModsResponse {
        pub fn builder() -> builder::SearchModsResponse {
            Default::default()
        }
    }
    ///`SortOrder`
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum SortOrder {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }
    impl ::std::fmt::Display for SortOrder {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }
    impl ::std::str::FromStr for SortOrder {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for SortOrder {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for SortOrder {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`SortableGameVersion`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct SortableGameVersion {
        #[serde(
            rename = "gameVersion",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "gameVersionName",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_name: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "gameVersionPadded",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_padded: ::std::option::Option<::std::string::String>,
        #[serde(
            rename = "gameVersionReleaseDate",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_release_date: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(
            rename = "gameVersionTypeId",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub game_version_type_id: ::std::option::Option<i32>,
    }
    impl SortableGameVersion {
        pub fn builder() -> builder::SortableGameVersion {
            Default::default()
        }
    }
    /// Types for composing complex structures.
    pub mod builder {
        #[derive(Clone, Debug)]
        pub struct Category {
            class_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            date_modified: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            display_index: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            game_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            icon_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            is_class: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            parent_category_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for Category {
            fn default() -> Self {
                Self {
                    class_id: Ok(Default::default()),
                    date_modified: Ok(Default::default()),
                    display_index: Ok(Default::default()),
                    game_id: Ok(Default::default()),
                    icon_url: Ok(Default::default()),
                    id: Ok(Default::default()),
                    is_class: Ok(Default::default()),
                    name: Ok(Default::default()),
                    parent_category_id: Ok(Default::default()),
                    slug: Ok(Default::default()),
                    url: Ok(Default::default()),
                }
            }
        }
        impl Category {
            pub fn class_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.class_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for class_id: {e}")
                    });
                self
            }
            pub fn date_modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.date_modified = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_modified: {e}")
                    });
                self
            }
            pub fn display_index<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.display_index = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for display_index: {e}")
                    });
                self
            }
            pub fn game_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_id: {e}")
                    });
                self
            }
            pub fn icon_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.icon_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for icon_url: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn is_class<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_class = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for is_class: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn parent_category_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.parent_category_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for parent_category_id: {e}"
                        )
                    });
                self
            }
            pub fn slug<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.slug = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for slug: {e}")
                    });
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for url: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<Category> for super::Category {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Category,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    class_id: value.class_id?,
                    date_modified: value.date_modified?,
                    display_index: value.display_index?,
                    game_id: value.game_id?,
                    icon_url: value.icon_url?,
                    id: value.id?,
                    is_class: value.is_class?,
                    name: value.name?,
                    parent_category_id: value.parent_category_id?,
                    slug: value.slug?,
                    url: value.url?,
                })
            }
        }
        impl ::std::convert::From<super::Category> for Category {
            fn from(value: super::Category) -> Self {
                Self {
                    class_id: Ok(value.class_id),
                    date_modified: Ok(value.date_modified),
                    display_index: Ok(value.display_index),
                    game_id: Ok(value.game_id),
                    icon_url: Ok(value.icon_url),
                    id: Ok(value.id),
                    is_class: Ok(value.is_class),
                    name: Ok(value.name),
                    parent_category_id: Ok(value.parent_category_id),
                    slug: Ok(value.slug),
                    url: Ok(value.url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FeaturedModsResponse {
            featured: ::std::result::Result<
                ::std::vec::Vec<super::Mod>,
                ::std::string::String,
            >,
            popular: ::std::result::Result<
                ::std::vec::Vec<super::Mod>,
                ::std::string::String,
            >,
            recently_updated: ::std::result::Result<
                ::std::vec::Vec<super::Mod>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FeaturedModsResponse {
            fn default() -> Self {
                Self {
                    featured: Ok(Default::default()),
                    popular: Ok(Default::default()),
                    recently_updated: Ok(Default::default()),
                }
            }
        }
        impl FeaturedModsResponse {
            pub fn featured<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Mod>>,
                T::Error: ::std::fmt::Display,
            {
                self.featured = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for featured: {e}")
                    });
                self
            }
            pub fn popular<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Mod>>,
                T::Error: ::std::fmt::Display,
            {
                self.popular = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for popular: {e}")
                    });
                self
            }
            pub fn recently_updated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Mod>>,
                T::Error: ::std::fmt::Display,
            {
                self.recently_updated = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for recently_updated: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FeaturedModsResponse>
        for super::FeaturedModsResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FeaturedModsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    featured: value.featured?,
                    popular: value.popular?,
                    recently_updated: value.recently_updated?,
                })
            }
        }
        impl ::std::convert::From<super::FeaturedModsResponse> for FeaturedModsResponse {
            fn from(value: super::FeaturedModsResponse) -> Self {
                Self {
                    featured: Ok(value.featured),
                    popular: Ok(value.popular),
                    recently_updated: Ok(value.recently_updated),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct File {
            alternate_file_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            dependencies: ::std::result::Result<
                ::std::vec::Vec<super::FileDependency>,
                ::std::string::String,
            >,
            display_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            download_count: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            download_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            early_access_end_date: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            expose_as_alternative: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            file_date: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            file_fingerprint: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            file_length: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            file_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            file_size_on_disk: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            file_status: ::std::result::Result<
                ::std::option::Option<super::FileStatus>,
                ::std::string::String,
            >,
            game_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            game_versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            hashes: ::std::result::Result<
                ::std::vec::Vec<super::FileHash>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            is_available: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            is_early_access_content: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            is_server_pack: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            mod_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            modules: ::std::result::Result<
                ::std::vec::Vec<super::FileModule>,
                ::std::string::String,
            >,
            parent_project_file_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            release_type: ::std::result::Result<
                ::std::option::Option<super::FileReleaseType>,
                ::std::string::String,
            >,
            server_pack_file_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            sortable_game_versions: ::std::result::Result<
                ::std::vec::Vec<super::SortableGameVersion>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for File {
            fn default() -> Self {
                Self {
                    alternate_file_id: Ok(Default::default()),
                    dependencies: Ok(Default::default()),
                    display_name: Ok(Default::default()),
                    download_count: Ok(Default::default()),
                    download_url: Ok(Default::default()),
                    early_access_end_date: Ok(Default::default()),
                    expose_as_alternative: Ok(Default::default()),
                    file_date: Ok(Default::default()),
                    file_fingerprint: Ok(Default::default()),
                    file_length: Ok(Default::default()),
                    file_name: Ok(Default::default()),
                    file_size_on_disk: Ok(Default::default()),
                    file_status: Ok(Default::default()),
                    game_id: Ok(Default::default()),
                    game_versions: Ok(Default::default()),
                    hashes: Ok(Default::default()),
                    id: Ok(Default::default()),
                    is_available: Ok(Default::default()),
                    is_early_access_content: Ok(Default::default()),
                    is_server_pack: Ok(Default::default()),
                    mod_id: Ok(Default::default()),
                    modules: Ok(Default::default()),
                    parent_project_file_id: Ok(Default::default()),
                    release_type: Ok(Default::default()),
                    server_pack_file_id: Ok(Default::default()),
                    sortable_game_versions: Ok(Default::default()),
                }
            }
        }
        impl File {
            pub fn alternate_file_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.alternate_file_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for alternate_file_id: {e}"
                        )
                    });
                self
            }
            pub fn dependencies<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::FileDependency>>,
                T::Error: ::std::fmt::Display,
            {
                self.dependencies = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for dependencies: {e}")
                    });
                self
            }
            pub fn display_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.display_name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for display_name: {e}")
                    });
                self
            }
            pub fn download_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.download_count = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for download_count: {e}"
                        )
                    });
                self
            }
            pub fn download_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.download_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for download_url: {e}")
                    });
                self
            }
            pub fn early_access_end_date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.early_access_end_date = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for early_access_end_date: {e}"
                        )
                    });
                self
            }
            pub fn expose_as_alternative<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.expose_as_alternative = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for expose_as_alternative: {e}"
                        )
                    });
                self
            }
            pub fn file_date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.file_date = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_date: {e}")
                    });
                self
            }
            pub fn file_fingerprint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_fingerprint = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for file_fingerprint: {e}"
                        )
                    });
                self
            }
            pub fn file_length<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_length = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_length: {e}")
                    });
                self
            }
            pub fn file_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_name: {e}")
                    });
                self
            }
            pub fn file_size_on_disk<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_size_on_disk = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for file_size_on_disk: {e}"
                        )
                    });
                self
            }
            pub fn file_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::FileStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_status: {e}")
                    });
                self
            }
            pub fn game_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_id: {e}")
                    });
                self
            }
            pub fn game_versions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_versions = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_versions: {e}")
                    });
                self
            }
            pub fn hashes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::FileHash>>,
                T::Error: ::std::fmt::Display,
            {
                self.hashes = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for hashes: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn is_available<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_available = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for is_available: {e}")
                    });
                self
            }
            pub fn is_early_access_content<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_early_access_content = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for is_early_access_content: {e}"
                        )
                    });
                self
            }
            pub fn is_server_pack<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_server_pack = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for is_server_pack: {e}"
                        )
                    });
                self
            }
            pub fn mod_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for mod_id: {e}")
                    });
                self
            }
            pub fn modules<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::FileModule>>,
                T::Error: ::std::fmt::Display,
            {
                self.modules = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for modules: {e}")
                    });
                self
            }
            pub fn parent_project_file_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.parent_project_file_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for parent_project_file_id: {e}"
                        )
                    });
                self
            }
            pub fn release_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::FileReleaseType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.release_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for release_type: {e}")
                    });
                self
            }
            pub fn server_pack_file_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.server_pack_file_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for server_pack_file_id: {e}"
                        )
                    });
                self
            }
            pub fn sortable_game_versions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::SortableGameVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.sortable_game_versions = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for sortable_game_versions: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<File> for super::File {
            type Error = super::error::ConversionError;
            fn try_from(
                value: File,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    alternate_file_id: value.alternate_file_id?,
                    dependencies: value.dependencies?,
                    display_name: value.display_name?,
                    download_count: value.download_count?,
                    download_url: value.download_url?,
                    early_access_end_date: value.early_access_end_date?,
                    expose_as_alternative: value.expose_as_alternative?,
                    file_date: value.file_date?,
                    file_fingerprint: value.file_fingerprint?,
                    file_length: value.file_length?,
                    file_name: value.file_name?,
                    file_size_on_disk: value.file_size_on_disk?,
                    file_status: value.file_status?,
                    game_id: value.game_id?,
                    game_versions: value.game_versions?,
                    hashes: value.hashes?,
                    id: value.id?,
                    is_available: value.is_available?,
                    is_early_access_content: value.is_early_access_content?,
                    is_server_pack: value.is_server_pack?,
                    mod_id: value.mod_id?,
                    modules: value.modules?,
                    parent_project_file_id: value.parent_project_file_id?,
                    release_type: value.release_type?,
                    server_pack_file_id: value.server_pack_file_id?,
                    sortable_game_versions: value.sortable_game_versions?,
                })
            }
        }
        impl ::std::convert::From<super::File> for File {
            fn from(value: super::File) -> Self {
                Self {
                    alternate_file_id: Ok(value.alternate_file_id),
                    dependencies: Ok(value.dependencies),
                    display_name: Ok(value.display_name),
                    download_count: Ok(value.download_count),
                    download_url: Ok(value.download_url),
                    early_access_end_date: Ok(value.early_access_end_date),
                    expose_as_alternative: Ok(value.expose_as_alternative),
                    file_date: Ok(value.file_date),
                    file_fingerprint: Ok(value.file_fingerprint),
                    file_length: Ok(value.file_length),
                    file_name: Ok(value.file_name),
                    file_size_on_disk: Ok(value.file_size_on_disk),
                    file_status: Ok(value.file_status),
                    game_id: Ok(value.game_id),
                    game_versions: Ok(value.game_versions),
                    hashes: Ok(value.hashes),
                    id: Ok(value.id),
                    is_available: Ok(value.is_available),
                    is_early_access_content: Ok(value.is_early_access_content),
                    is_server_pack: Ok(value.is_server_pack),
                    mod_id: Ok(value.mod_id),
                    modules: Ok(value.modules),
                    parent_project_file_id: Ok(value.parent_project_file_id),
                    release_type: Ok(value.release_type),
                    server_pack_file_id: Ok(value.server_pack_file_id),
                    sortable_game_versions: Ok(value.sortable_game_versions),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FileDependency {
            mod_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            relation_type: ::std::result::Result<
                ::std::option::Option<super::FileRelationType>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FileDependency {
            fn default() -> Self {
                Self {
                    mod_id: Ok(Default::default()),
                    relation_type: Ok(Default::default()),
                }
            }
        }
        impl FileDependency {
            pub fn mod_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for mod_id: {e}")
                    });
                self
            }
            pub fn relation_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::FileRelationType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.relation_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for relation_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FileDependency> for super::FileDependency {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FileDependency,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    mod_id: value.mod_id?,
                    relation_type: value.relation_type?,
                })
            }
        }
        impl ::std::convert::From<super::FileDependency> for FileDependency {
            fn from(value: super::FileDependency) -> Self {
                Self {
                    mod_id: Ok(value.mod_id),
                    relation_type: Ok(value.relation_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FileHash {
            algo: ::std::result::Result<
                ::std::option::Option<super::HashAlgo>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FileHash {
            fn default() -> Self {
                Self {
                    algo: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }
        impl FileHash {
            pub fn algo<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::HashAlgo>>,
                T::Error: ::std::fmt::Display,
            {
                self.algo = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for algo: {e}")
                    });
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for value: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FileHash> for super::FileHash {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FileHash,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    algo: value.algo?,
                    value: value.value?,
                })
            }
        }
        impl ::std::convert::From<super::FileHash> for FileHash {
            fn from(value: super::FileHash) -> Self {
                Self {
                    algo: Ok(value.algo),
                    value: Ok(value.value),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FileIndex {
            file_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            filename: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            game_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            game_version_type_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            mod_loader: ::std::result::Result<
                ::std::option::Option<super::ModLoaderType>,
                ::std::string::String,
            >,
            release_type: ::std::result::Result<
                ::std::option::Option<super::FileReleaseType>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FileIndex {
            fn default() -> Self {
                Self {
                    file_id: Ok(Default::default()),
                    filename: Ok(Default::default()),
                    game_version: Ok(Default::default()),
                    game_version_type_id: Ok(Default::default()),
                    mod_loader: Ok(Default::default()),
                    release_type: Ok(Default::default()),
                }
            }
        }
        impl FileIndex {
            pub fn file_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_id: {e}")
                    });
                self
            }
            pub fn filename<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.filename = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for filename: {e}")
                    });
                self
            }
            pub fn game_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_version: {e}")
                    });
                self
            }
            pub fn game_version_type_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_type_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_type_id: {e}"
                        )
                    });
                self
            }
            pub fn mod_loader<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ModLoaderType>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_loader = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for mod_loader: {e}")
                    });
                self
            }
            pub fn release_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::FileReleaseType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.release_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for release_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FileIndex> for super::FileIndex {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FileIndex,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    file_id: value.file_id?,
                    filename: value.filename?,
                    game_version: value.game_version?,
                    game_version_type_id: value.game_version_type_id?,
                    mod_loader: value.mod_loader?,
                    release_type: value.release_type?,
                })
            }
        }
        impl ::std::convert::From<super::FileIndex> for FileIndex {
            fn from(value: super::FileIndex) -> Self {
                Self {
                    file_id: Ok(value.file_id),
                    filename: Ok(value.filename),
                    game_version: Ok(value.game_version),
                    game_version_type_id: Ok(value.game_version_type_id),
                    mod_loader: Ok(value.mod_loader),
                    release_type: Ok(value.release_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FileModule {
            fingerprint: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FileModule {
            fn default() -> Self {
                Self {
                    fingerprint: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }
        impl FileModule {
            pub fn fingerprint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.fingerprint = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for fingerprint: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FileModule> for super::FileModule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FileModule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    fingerprint: value.fingerprint?,
                    name: value.name?,
                })
            }
        }
        impl ::std::convert::From<super::FileModule> for FileModule {
            fn from(value: super::FileModule) -> Self {
                Self {
                    fingerprint: Ok(value.fingerprint),
                    name: Ok(value.name),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FingerprintFuzzyMatch {
            file: ::std::result::Result<
                ::std::option::Option<super::File>,
                ::std::string::String,
            >,
            fingerprints: ::std::result::Result<
                ::std::vec::Vec<i64>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            latest_files: ::std::result::Result<
                ::std::vec::Vec<super::File>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FingerprintFuzzyMatch {
            fn default() -> Self {
                Self {
                    file: Ok(Default::default()),
                    fingerprints: Ok(Default::default()),
                    id: Ok(Default::default()),
                    latest_files: Ok(Default::default()),
                }
            }
        }
        impl FingerprintFuzzyMatch {
            pub fn file<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::File>>,
                T::Error: ::std::fmt::Display,
            {
                self.file = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file: {e}")
                    });
                self
            }
            pub fn fingerprints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.fingerprints = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for fingerprints: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn latest_files<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::File>>,
                T::Error: ::std::fmt::Display,
            {
                self.latest_files = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for latest_files: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FingerprintFuzzyMatch>
        for super::FingerprintFuzzyMatch {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FingerprintFuzzyMatch,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    file: value.file?,
                    fingerprints: value.fingerprints?,
                    id: value.id?,
                    latest_files: value.latest_files?,
                })
            }
        }
        impl ::std::convert::From<super::FingerprintFuzzyMatch>
        for FingerprintFuzzyMatch {
            fn from(value: super::FingerprintFuzzyMatch) -> Self {
                Self {
                    file: Ok(value.file),
                    fingerprints: Ok(value.fingerprints),
                    id: Ok(value.id),
                    latest_files: Ok(value.latest_files),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FingerprintFuzzyMatchResult {
            fuzzy_matches: ::std::result::Result<
                ::std::vec::Vec<super::FingerprintFuzzyMatch>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FingerprintFuzzyMatchResult {
            fn default() -> Self {
                Self {
                    fuzzy_matches: Ok(Default::default()),
                }
            }
        }
        impl FingerprintFuzzyMatchResult {
            pub fn fuzzy_matches<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::FingerprintFuzzyMatch>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.fuzzy_matches = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for fuzzy_matches: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FingerprintFuzzyMatchResult>
        for super::FingerprintFuzzyMatchResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FingerprintFuzzyMatchResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    fuzzy_matches: value.fuzzy_matches?,
                })
            }
        }
        impl ::std::convert::From<super::FingerprintFuzzyMatchResult>
        for FingerprintFuzzyMatchResult {
            fn from(value: super::FingerprintFuzzyMatchResult) -> Self {
                Self {
                    fuzzy_matches: Ok(value.fuzzy_matches),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FingerprintMatch {
            file: ::std::result::Result<
                ::std::option::Option<super::File>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            latest_files: ::std::result::Result<
                ::std::vec::Vec<super::File>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FingerprintMatch {
            fn default() -> Self {
                Self {
                    file: Ok(Default::default()),
                    id: Ok(Default::default()),
                    latest_files: Ok(Default::default()),
                }
            }
        }
        impl FingerprintMatch {
            pub fn file<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::File>>,
                T::Error: ::std::fmt::Display,
            {
                self.file = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn latest_files<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::File>>,
                T::Error: ::std::fmt::Display,
            {
                self.latest_files = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for latest_files: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FingerprintMatch> for super::FingerprintMatch {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FingerprintMatch,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    file: value.file?,
                    id: value.id?,
                    latest_files: value.latest_files?,
                })
            }
        }
        impl ::std::convert::From<super::FingerprintMatch> for FingerprintMatch {
            fn from(value: super::FingerprintMatch) -> Self {
                Self {
                    file: Ok(value.file),
                    id: Ok(value.id),
                    latest_files: Ok(value.latest_files),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FingerprintsMatchesResult {
            exact_fingerprints: ::std::result::Result<
                ::std::vec::Vec<i64>,
                ::std::string::String,
            >,
            exact_matches: ::std::result::Result<
                ::std::vec::Vec<super::FingerprintMatch>,
                ::std::string::String,
            >,
            installed_fingerprints: ::std::result::Result<
                ::std::vec::Vec<i64>,
                ::std::string::String,
            >,
            is_cache_built: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            partial_match_fingerprints: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            partial_matches: ::std::result::Result<
                ::std::vec::Vec<super::FingerprintMatch>,
                ::std::string::String,
            >,
            unmatched_fingerprints: ::std::result::Result<
                ::std::vec::Vec<i64>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FingerprintsMatchesResult {
            fn default() -> Self {
                Self {
                    exact_fingerprints: Ok(Default::default()),
                    exact_matches: Ok(Default::default()),
                    installed_fingerprints: Ok(Default::default()),
                    is_cache_built: Ok(Default::default()),
                    partial_match_fingerprints: Ok(Default::default()),
                    partial_matches: Ok(Default::default()),
                    unmatched_fingerprints: Ok(Default::default()),
                }
            }
        }
        impl FingerprintsMatchesResult {
            pub fn exact_fingerprints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.exact_fingerprints = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for exact_fingerprints: {e}"
                        )
                    });
                self
            }
            pub fn exact_matches<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::FingerprintMatch>>,
                T::Error: ::std::fmt::Display,
            {
                self.exact_matches = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for exact_matches: {e}")
                    });
                self
            }
            pub fn installed_fingerprints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.installed_fingerprints = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for installed_fingerprints: {e}"
                        )
                    });
                self
            }
            pub fn is_cache_built<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_cache_built = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for is_cache_built: {e}"
                        )
                    });
                self
            }
            pub fn partial_match_fingerprints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.partial_match_fingerprints = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for partial_match_fingerprints: {e}"
                        )
                    });
                self
            }
            pub fn partial_matches<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::FingerprintMatch>>,
                T::Error: ::std::fmt::Display,
            {
                self.partial_matches = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for partial_matches: {e}"
                        )
                    });
                self
            }
            pub fn unmatched_fingerprints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.unmatched_fingerprints = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for unmatched_fingerprints: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FingerprintsMatchesResult>
        for super::FingerprintsMatchesResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FingerprintsMatchesResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    exact_fingerprints: value.exact_fingerprints?,
                    exact_matches: value.exact_matches?,
                    installed_fingerprints: value.installed_fingerprints?,
                    is_cache_built: value.is_cache_built?,
                    partial_match_fingerprints: value.partial_match_fingerprints?,
                    partial_matches: value.partial_matches?,
                    unmatched_fingerprints: value.unmatched_fingerprints?,
                })
            }
        }
        impl ::std::convert::From<super::FingerprintsMatchesResult>
        for FingerprintsMatchesResult {
            fn from(value: super::FingerprintsMatchesResult) -> Self {
                Self {
                    exact_fingerprints: Ok(value.exact_fingerprints),
                    exact_matches: Ok(value.exact_matches),
                    installed_fingerprints: Ok(value.installed_fingerprints),
                    is_cache_built: Ok(value.is_cache_built),
                    partial_match_fingerprints: Ok(value.partial_match_fingerprints),
                    partial_matches: Ok(value.partial_matches),
                    unmatched_fingerprints: Ok(value.unmatched_fingerprints),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct FolderFingerprint {
            fingerprints: ::std::result::Result<
                ::std::vec::Vec<i64>,
                ::std::string::String,
            >,
            foldername: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for FolderFingerprint {
            fn default() -> Self {
                Self {
                    fingerprints: Ok(Default::default()),
                    foldername: Ok(Default::default()),
                }
            }
        }
        impl FolderFingerprint {
            pub fn fingerprints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.fingerprints = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for fingerprints: {e}")
                    });
                self
            }
            pub fn foldername<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.foldername = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for foldername: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<FolderFingerprint> for super::FolderFingerprint {
            type Error = super::error::ConversionError;
            fn try_from(
                value: FolderFingerprint,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    fingerprints: value.fingerprints?,
                    foldername: value.foldername?,
                })
            }
        }
        impl ::std::convert::From<super::FolderFingerprint> for FolderFingerprint {
            fn from(value: super::FolderFingerprint) -> Self {
                Self {
                    fingerprints: Ok(value.fingerprints),
                    foldername: Ok(value.foldername),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Game {
            api_status: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            assets: ::std::result::Result<
                ::std::option::Option<super::GameAssets>,
                ::std::string::String,
            >,
            date_modified: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for Game {
            fn default() -> Self {
                Self {
                    api_status: Ok(Default::default()),
                    assets: Ok(Default::default()),
                    date_modified: Ok(Default::default()),
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                    slug: Ok(Default::default()),
                    status: Ok(Default::default()),
                }
            }
        }
        impl Game {
            pub fn api_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.api_status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for api_status: {e}")
                    });
                self
            }
            pub fn assets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::GameAssets>>,
                T::Error: ::std::fmt::Display,
            {
                self.assets = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for assets: {e}")
                    });
                self
            }
            pub fn date_modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.date_modified = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_modified: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn slug<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.slug = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for slug: {e}")
                    });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for status: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<Game> for super::Game {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Game,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    api_status: value.api_status?,
                    assets: value.assets?,
                    date_modified: value.date_modified?,
                    id: value.id?,
                    name: value.name?,
                    slug: value.slug?,
                    status: value.status?,
                })
            }
        }
        impl ::std::convert::From<super::Game> for Game {
            fn from(value: super::Game) -> Self {
                Self {
                    api_status: Ok(value.api_status),
                    assets: Ok(value.assets),
                    date_modified: Ok(value.date_modified),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    slug: Ok(value.slug),
                    status: Ok(value.status),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GameAssets {
            cover_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            icon_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            tile_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GameAssets {
            fn default() -> Self {
                Self {
                    cover_url: Ok(Default::default()),
                    icon_url: Ok(Default::default()),
                    tile_url: Ok(Default::default()),
                }
            }
        }
        impl GameAssets {
            pub fn cover_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cover_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for cover_url: {e}")
                    });
                self
            }
            pub fn icon_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.icon_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for icon_url: {e}")
                    });
                self
            }
            pub fn tile_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.tile_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for tile_url: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GameAssets> for super::GameAssets {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GameAssets,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cover_url: value.cover_url?,
                    icon_url: value.icon_url?,
                    tile_url: value.tile_url?,
                })
            }
        }
        impl ::std::convert::From<super::GameAssets> for GameAssets {
            fn from(value: super::GameAssets) -> Self {
                Self {
                    cover_url: Ok(value.cover_url),
                    icon_url: Ok(value.icon_url),
                    tile_url: Ok(value.tile_url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GameVersion {
            type_: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GameVersion {
            fn default() -> Self {
                Self {
                    type_: Ok(Default::default()),
                    versions: Ok(Default::default()),
                }
            }
        }
        impl GameVersion {
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for type_: {e}")
                    });
                self
            }
            pub fn versions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.versions = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for versions: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GameVersion> for super::GameVersion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GameVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    type_: value.type_?,
                    versions: value.versions?,
                })
            }
        }
        impl ::std::convert::From<super::GameVersion> for GameVersion {
            fn from(value: super::GameVersion) -> Self {
                Self {
                    type_: Ok(value.type_),
                    versions: Ok(value.versions),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GameVersionType {
            game_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            is_syncable: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::GameVersionTypeStatus>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GameVersionType {
            fn default() -> Self {
                Self {
                    game_id: Ok(Default::default()),
                    id: Ok(Default::default()),
                    is_syncable: Ok(Default::default()),
                    name: Ok(Default::default()),
                    slug: Ok(Default::default()),
                    status: Ok(Default::default()),
                }
            }
        }
        impl GameVersionType {
            pub fn game_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_id: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn is_syncable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_syncable = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for is_syncable: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn slug<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.slug = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for slug: {e}")
                    });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::GameVersionTypeStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for status: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GameVersionType> for super::GameVersionType {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GameVersionType,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    game_id: value.game_id?,
                    id: value.id?,
                    is_syncable: value.is_syncable?,
                    name: value.name?,
                    slug: value.slug?,
                    status: value.status?,
                })
            }
        }
        impl ::std::convert::From<super::GameVersionType> for GameVersionType {
            fn from(value: super::GameVersionType) -> Self {
                Self {
                    game_id: Ok(value.game_id),
                    id: Ok(value.id),
                    is_syncable: Ok(value.is_syncable),
                    name: Ok(value.name),
                    slug: Ok(value.slug),
                    status: Ok(value.status),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GameVersionsByType2 {
            type_: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GameVersionsByType2 {
            fn default() -> Self {
                Self {
                    type_: Ok(Default::default()),
                    versions: Ok(Default::default()),
                }
            }
        }
        impl GameVersionsByType2 {
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for type_: {e}")
                    });
                self
            }
            pub fn versions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.versions = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for versions: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GameVersionsByType2>
        for super::GameVersionsByType2 {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GameVersionsByType2,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    type_: value.type_?,
                    versions: value.versions?,
                })
            }
        }
        impl ::std::convert::From<super::GameVersionsByType2> for GameVersionsByType2 {
            fn from(value: super::GameVersionsByType2) -> Self {
                Self {
                    type_: Ok(value.type_),
                    versions: Ok(value.versions),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetCategoriesResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::Category>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetCategoriesResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetCategoriesResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Category>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetCategoriesResponse>
        for super::GetCategoriesResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetCategoriesResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetCategoriesResponse>
        for GetCategoriesResponse {
            fn from(value: super::GetCategoriesResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetFeaturedModsRequestBody {
            excluded_mod_ids: ::std::result::Result<
                ::std::vec::Vec<i32>,
                ::std::string::String,
            >,
            game_id: ::std::result::Result<i32, ::std::string::String>,
            game_version_type_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetFeaturedModsRequestBody {
            fn default() -> Self {
                Self {
                    excluded_mod_ids: Ok(Default::default()),
                    game_id: Err("no value supplied for game_id".to_string()),
                    game_version_type_id: Ok(Default::default()),
                }
            }
        }
        impl GetFeaturedModsRequestBody {
            pub fn excluded_mod_ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.excluded_mod_ids = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for excluded_mod_ids: {e}"
                        )
                    });
                self
            }
            pub fn game_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i32>,
                T::Error: ::std::fmt::Display,
            {
                self.game_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_id: {e}")
                    });
                self
            }
            pub fn game_version_type_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_type_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_type_id: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetFeaturedModsRequestBody>
        for super::GetFeaturedModsRequestBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetFeaturedModsRequestBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    excluded_mod_ids: value.excluded_mod_ids?,
                    game_id: value.game_id?,
                    game_version_type_id: value.game_version_type_id?,
                })
            }
        }
        impl ::std::convert::From<super::GetFeaturedModsRequestBody>
        for GetFeaturedModsRequestBody {
            fn from(value: super::GetFeaturedModsRequestBody) -> Self {
                Self {
                    excluded_mod_ids: Ok(value.excluded_mod_ids),
                    game_id: Ok(value.game_id),
                    game_version_type_id: Ok(value.game_version_type_id),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetFeaturedModsResponse {
            data: ::std::result::Result<
                ::std::option::Option<super::FeaturedModsResponse>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetFeaturedModsResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetFeaturedModsResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::FeaturedModsResponse>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetFeaturedModsResponse>
        for super::GetFeaturedModsResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetFeaturedModsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetFeaturedModsResponse>
        for GetFeaturedModsResponse {
            fn from(value: super::GetFeaturedModsResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetFingerprintFuzzyMatchesResponse {
            data: ::std::result::Result<
                ::std::option::Option<super::FingerprintFuzzyMatchResult>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetFingerprintFuzzyMatchesResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetFingerprintFuzzyMatchesResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::FingerprintFuzzyMatchResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetFingerprintFuzzyMatchesResponse>
        for super::GetFingerprintFuzzyMatchesResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetFingerprintFuzzyMatchesResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetFingerprintFuzzyMatchesResponse>
        for GetFingerprintFuzzyMatchesResponse {
            fn from(value: super::GetFingerprintFuzzyMatchesResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetFingerprintMatchesRequestBody {
            fingerprints: ::std::result::Result<
                ::std::vec::Vec<i64>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetFingerprintMatchesRequestBody {
            fn default() -> Self {
                Self {
                    fingerprints: Err("no value supplied for fingerprints".to_string()),
                }
            }
        }
        impl GetFingerprintMatchesRequestBody {
            pub fn fingerprints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.fingerprints = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for fingerprints: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetFingerprintMatchesRequestBody>
        for super::GetFingerprintMatchesRequestBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetFingerprintMatchesRequestBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    fingerprints: value.fingerprints?,
                })
            }
        }
        impl ::std::convert::From<super::GetFingerprintMatchesRequestBody>
        for GetFingerprintMatchesRequestBody {
            fn from(value: super::GetFingerprintMatchesRequestBody) -> Self {
                Self {
                    fingerprints: Ok(value.fingerprints),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetFingerprintMatchesResponse {
            data: ::std::result::Result<
                ::std::option::Option<super::FingerprintsMatchesResult>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetFingerprintMatchesResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetFingerprintMatchesResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::FingerprintsMatchesResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetFingerprintMatchesResponse>
        for super::GetFingerprintMatchesResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetFingerprintMatchesResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetFingerprintMatchesResponse>
        for GetFingerprintMatchesResponse {
            fn from(value: super::GetFingerprintMatchesResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetFuzzyMatchesRequestBody {
            fingerprints: ::std::result::Result<
                ::std::vec::Vec<super::FolderFingerprint>,
                ::std::string::String,
            >,
            game_id: ::std::result::Result<i32, ::std::string::String>,
        }
        impl ::std::default::Default for GetFuzzyMatchesRequestBody {
            fn default() -> Self {
                Self {
                    fingerprints: Err("no value supplied for fingerprints".to_string()),
                    game_id: Err("no value supplied for game_id".to_string()),
                }
            }
        }
        impl GetFuzzyMatchesRequestBody {
            pub fn fingerprints<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::FolderFingerprint>>,
                T::Error: ::std::fmt::Display,
            {
                self.fingerprints = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for fingerprints: {e}")
                    });
                self
            }
            pub fn game_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i32>,
                T::Error: ::std::fmt::Display,
            {
                self.game_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_id: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetFuzzyMatchesRequestBody>
        for super::GetFuzzyMatchesRequestBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetFuzzyMatchesRequestBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    fingerprints: value.fingerprints?,
                    game_id: value.game_id?,
                })
            }
        }
        impl ::std::convert::From<super::GetFuzzyMatchesRequestBody>
        for GetFuzzyMatchesRequestBody {
            fn from(value: super::GetFuzzyMatchesRequestBody) -> Self {
                Self {
                    fingerprints: Ok(value.fingerprints),
                    game_id: Ok(value.game_id),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetGameResponse {
            data: ::std::result::Result<
                ::std::option::Option<super::Game>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetGameResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetGameResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Game>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetGameResponse> for super::GetGameResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetGameResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetGameResponse> for GetGameResponse {
            fn from(value: super::GetGameResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetGamesResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::Game>,
                ::std::string::String,
            >,
            pagination: ::std::result::Result<
                ::std::option::Option<super::Pagination>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetGamesResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                    pagination: Ok(Default::default()),
                }
            }
        }
        impl GetGamesResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Game>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
            pub fn pagination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Pagination>>,
                T::Error: ::std::fmt::Display,
            {
                self.pagination = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for pagination: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetGamesResponse> for super::GetGamesResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetGamesResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    data: value.data?,
                    pagination: value.pagination?,
                })
            }
        }
        impl ::std::convert::From<super::GetGamesResponse> for GetGamesResponse {
            fn from(value: super::GetGamesResponse) -> Self {
                Self {
                    data: Ok(value.data),
                    pagination: Ok(value.pagination),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetMinecraftModLoadersResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::MinecraftModLoaderIndex>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetMinecraftModLoadersResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetMinecraftModLoadersResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::MinecraftModLoaderIndex>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetMinecraftModLoadersResponse>
        for super::GetMinecraftModLoadersResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetMinecraftModLoadersResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetMinecraftModLoadersResponse>
        for GetMinecraftModLoadersResponse {
            fn from(value: super::GetMinecraftModLoadersResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetMinecraftVersionsResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::MinecraftGameVersion>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetMinecraftVersionsResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetMinecraftVersionsResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MinecraftGameVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetMinecraftVersionsResponse>
        for super::GetMinecraftVersionsResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetMinecraftVersionsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetMinecraftVersionsResponse>
        for GetMinecraftVersionsResponse {
            fn from(value: super::GetMinecraftVersionsResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModDescriptionResponse {
            data: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetModDescriptionResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetModDescriptionResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModDescriptionResponse>
        for super::GetModDescriptionResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModDescriptionResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetModDescriptionResponse>
        for GetModDescriptionResponse {
            fn from(value: super::GetModDescriptionResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModFileChangelogResponse {
            data: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetModFileChangelogResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetModFileChangelogResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModFileChangelogResponse>
        for super::GetModFileChangelogResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModFileChangelogResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetModFileChangelogResponse>
        for GetModFileChangelogResponse {
            fn from(value: super::GetModFileChangelogResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModFileDownloadUrlResponse {
            data: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetModFileDownloadUrlResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetModFileDownloadUrlResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModFileDownloadUrlResponse>
        for super::GetModFileDownloadUrlResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModFileDownloadUrlResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetModFileDownloadUrlResponse>
        for GetModFileDownloadUrlResponse {
            fn from(value: super::GetModFileDownloadUrlResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModFileResponse {
            data: ::std::result::Result<
                ::std::option::Option<super::File>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetModFileResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetModFileResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::File>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModFileResponse> for super::GetModFileResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModFileResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetModFileResponse> for GetModFileResponse {
            fn from(value: super::GetModFileResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModFilesRequestBody {
            file_ids: ::std::result::Result<::std::vec::Vec<i32>, ::std::string::String>,
        }
        impl ::std::default::Default for GetModFilesRequestBody {
            fn default() -> Self {
                Self {
                    file_ids: Err("no value supplied for file_ids".to_string()),
                }
            }
        }
        impl GetModFilesRequestBody {
            pub fn file_ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_ids = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_ids: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModFilesRequestBody>
        for super::GetModFilesRequestBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModFilesRequestBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { file_ids: value.file_ids? })
            }
        }
        impl ::std::convert::From<super::GetModFilesRequestBody>
        for GetModFilesRequestBody {
            fn from(value: super::GetModFilesRequestBody) -> Self {
                Self {
                    file_ids: Ok(value.file_ids),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModFilesResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::File>,
                ::std::string::String,
            >,
            pagination: ::std::result::Result<
                ::std::option::Option<super::Pagination>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetModFilesResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                    pagination: Ok(Default::default()),
                }
            }
        }
        impl GetModFilesResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::File>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
            pub fn pagination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Pagination>>,
                T::Error: ::std::fmt::Display,
            {
                self.pagination = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for pagination: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModFilesResponse>
        for super::GetModFilesResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModFilesResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    data: value.data?,
                    pagination: value.pagination?,
                })
            }
        }
        impl ::std::convert::From<super::GetModFilesResponse> for GetModFilesResponse {
            fn from(value: super::GetModFilesResponse) -> Self {
                Self {
                    data: Ok(value.data),
                    pagination: Ok(value.pagination),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModResponse {
            data: ::std::result::Result<
                ::std::option::Option<super::Mod>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetModResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetModResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Mod>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModResponse> for super::GetModResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetModResponse> for GetModResponse {
            fn from(value: super::GetModResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModsByIdsListRequestBody {
            filter_pc_only: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            mod_ids: ::std::result::Result<::std::vec::Vec<i32>, ::std::string::String>,
        }
        impl ::std::default::Default for GetModsByIdsListRequestBody {
            fn default() -> Self {
                Self {
                    filter_pc_only: Ok(Default::default()),
                    mod_ids: Err("no value supplied for mod_ids".to_string()),
                }
            }
        }
        impl GetModsByIdsListRequestBody {
            pub fn filter_pc_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.filter_pc_only = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for filter_pc_only: {e}"
                        )
                    });
                self
            }
            pub fn mod_ids<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_ids = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for mod_ids: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModsByIdsListRequestBody>
        for super::GetModsByIdsListRequestBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModsByIdsListRequestBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    filter_pc_only: value.filter_pc_only?,
                    mod_ids: value.mod_ids?,
                })
            }
        }
        impl ::std::convert::From<super::GetModsByIdsListRequestBody>
        for GetModsByIdsListRequestBody {
            fn from(value: super::GetModsByIdsListRequestBody) -> Self {
                Self {
                    filter_pc_only: Ok(value.filter_pc_only),
                    mod_ids: Ok(value.mod_ids),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetModsResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::Mod>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetModsResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetModsResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Mod>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetModsResponse> for super::GetModsResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetModsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetModsResponse> for GetModsResponse {
            fn from(value: super::GetModsResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetSpecificMinecraftModLoaderResponse {
            data: ::std::result::Result<
                ::std::option::Option<super::MinecraftModLoaderVersion>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetSpecificMinecraftModLoaderResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetSpecificMinecraftModLoaderResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MinecraftModLoaderVersion>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetSpecificMinecraftModLoaderResponse>
        for super::GetSpecificMinecraftModLoaderResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetSpecificMinecraftModLoaderResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetSpecificMinecraftModLoaderResponse>
        for GetSpecificMinecraftModLoaderResponse {
            fn from(value: super::GetSpecificMinecraftModLoaderResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetSpecificMinecraftVersionResponse {
            data: ::std::result::Result<
                ::std::option::Option<super::MinecraftGameVersion>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetSpecificMinecraftVersionResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetSpecificMinecraftVersionResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MinecraftGameVersion>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetSpecificMinecraftVersionResponse>
        for super::GetSpecificMinecraftVersionResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetSpecificMinecraftVersionResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetSpecificMinecraftVersionResponse>
        for GetSpecificMinecraftVersionResponse {
            fn from(value: super::GetSpecificMinecraftVersionResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetVersionTypesResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::GameVersionType>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetVersionTypesResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetVersionTypesResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::GameVersionType>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetVersionTypesResponse>
        for super::GetVersionTypesResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetVersionTypesResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetVersionTypesResponse>
        for GetVersionTypesResponse {
            fn from(value: super::GetVersionTypesResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetVersionsResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::GameVersion>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetVersionsResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetVersionsResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::GameVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetVersionsResponse>
        for super::GetVersionsResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetVersionsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetVersionsResponse> for GetVersionsResponse {
            fn from(value: super::GetVersionsResponse) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetVersionsV2Response {
            data: ::std::result::Result<
                ::std::vec::Vec<super::GameVersionsByType2>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetVersionsV2Response {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                }
            }
        }
        impl GetVersionsV2Response {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::GameVersionsByType2>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetVersionsV2Response>
        for super::GetVersionsV2Response {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetVersionsV2Response,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::GetVersionsV2Response>
        for GetVersionsV2Response {
            fn from(value: super::GetVersionsV2Response) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct MinecraftGameVersion {
            approved: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            date_modified: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            game_version_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            game_version_status: ::std::result::Result<
                ::std::option::Option<super::GameVersionStatus>,
                ::std::string::String,
            >,
            game_version_type_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            game_version_type_status: ::std::result::Result<
                ::std::option::Option<super::GameVersionTypeStatus>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            jar_download_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            json_download_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            version_string: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for MinecraftGameVersion {
            fn default() -> Self {
                Self {
                    approved: Ok(Default::default()),
                    date_modified: Ok(Default::default()),
                    game_version_id: Ok(Default::default()),
                    game_version_status: Ok(Default::default()),
                    game_version_type_id: Ok(Default::default()),
                    game_version_type_status: Ok(Default::default()),
                    id: Ok(Default::default()),
                    jar_download_url: Ok(Default::default()),
                    json_download_url: Ok(Default::default()),
                    version_string: Ok(Default::default()),
                }
            }
        }
        impl MinecraftGameVersion {
            pub fn approved<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.approved = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for approved: {e}")
                    });
                self
            }
            pub fn date_modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.date_modified = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_modified: {e}")
                    });
                self
            }
            pub fn game_version_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_id: {e}"
                        )
                    });
                self
            }
            pub fn game_version_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::GameVersionStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_status: {e}"
                        )
                    });
                self
            }
            pub fn game_version_type_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_type_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_type_id: {e}"
                        )
                    });
                self
            }
            pub fn game_version_type_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::GameVersionTypeStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_type_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_type_status: {e}"
                        )
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn jar_download_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.jar_download_url = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for jar_download_url: {e}"
                        )
                    });
                self
            }
            pub fn json_download_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.json_download_url = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for json_download_url: {e}"
                        )
                    });
                self
            }
            pub fn version_string<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.version_string = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for version_string: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<MinecraftGameVersion>
        for super::MinecraftGameVersion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MinecraftGameVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    approved: value.approved?,
                    date_modified: value.date_modified?,
                    game_version_id: value.game_version_id?,
                    game_version_status: value.game_version_status?,
                    game_version_type_id: value.game_version_type_id?,
                    game_version_type_status: value.game_version_type_status?,
                    id: value.id?,
                    jar_download_url: value.jar_download_url?,
                    json_download_url: value.json_download_url?,
                    version_string: value.version_string?,
                })
            }
        }
        impl ::std::convert::From<super::MinecraftGameVersion> for MinecraftGameVersion {
            fn from(value: super::MinecraftGameVersion) -> Self {
                Self {
                    approved: Ok(value.approved),
                    date_modified: Ok(value.date_modified),
                    game_version_id: Ok(value.game_version_id),
                    game_version_status: Ok(value.game_version_status),
                    game_version_type_id: Ok(value.game_version_type_id),
                    game_version_type_status: Ok(value.game_version_type_status),
                    id: Ok(value.id),
                    jar_download_url: Ok(value.jar_download_url),
                    json_download_url: Ok(value.json_download_url),
                    version_string: Ok(value.version_string),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct MinecraftModLoaderIndex {
            date_modified: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            game_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            latest: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            recommended: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::ModLoaderType>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for MinecraftModLoaderIndex {
            fn default() -> Self {
                Self {
                    date_modified: Ok(Default::default()),
                    game_version: Ok(Default::default()),
                    latest: Ok(Default::default()),
                    name: Ok(Default::default()),
                    recommended: Ok(Default::default()),
                    type_: Ok(Default::default()),
                }
            }
        }
        impl MinecraftModLoaderIndex {
            pub fn date_modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.date_modified = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_modified: {e}")
                    });
                self
            }
            pub fn game_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_version: {e}")
                    });
                self
            }
            pub fn latest<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.latest = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for latest: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn recommended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.recommended = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for recommended: {e}")
                    });
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ModLoaderType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for type_: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<MinecraftModLoaderIndex>
        for super::MinecraftModLoaderIndex {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MinecraftModLoaderIndex,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    date_modified: value.date_modified?,
                    game_version: value.game_version?,
                    latest: value.latest?,
                    name: value.name?,
                    recommended: value.recommended?,
                    type_: value.type_?,
                })
            }
        }
        impl ::std::convert::From<super::MinecraftModLoaderIndex>
        for MinecraftModLoaderIndex {
            fn from(value: super::MinecraftModLoaderIndex) -> Self {
                Self {
                    date_modified: Ok(value.date_modified),
                    game_version: Ok(value.game_version),
                    latest: Ok(value.latest),
                    name: Ok(value.name),
                    recommended: Ok(value.recommended),
                    type_: Ok(value.type_),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct MinecraftModLoaderVersion {
            additional_files_json: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            approved: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            date_modified: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            download_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            filename: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            forge_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            game_version_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            install_method: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            install_profile_json: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            latest: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            libraries_install_location: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            maven_version_string: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            mc_game_version_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            mc_game_version_status: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            mc_game_version_type_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            mc_game_version_type_status: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            minecraft_game_version_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            minecraft_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            mod_loader_game_version_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            mod_loader_game_version_status: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            mod_loader_game_version_type_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            mod_loader_game_version_type_status: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            recommended: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::ModLoaderType>,
                ::std::string::String,
            >,
            version_json: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for MinecraftModLoaderVersion {
            fn default() -> Self {
                Self {
                    additional_files_json: Ok(Default::default()),
                    approved: Ok(Default::default()),
                    date_modified: Ok(Default::default()),
                    download_url: Ok(Default::default()),
                    filename: Ok(Default::default()),
                    forge_version: Ok(Default::default()),
                    game_version_id: Ok(Default::default()),
                    id: Ok(Default::default()),
                    install_method: Ok(Default::default()),
                    install_profile_json: Ok(Default::default()),
                    latest: Ok(Default::default()),
                    libraries_install_location: Ok(Default::default()),
                    maven_version_string: Ok(Default::default()),
                    mc_game_version_id: Ok(Default::default()),
                    mc_game_version_status: Ok(Default::default()),
                    mc_game_version_type_id: Ok(Default::default()),
                    mc_game_version_type_status: Ok(Default::default()),
                    minecraft_game_version_id: Ok(Default::default()),
                    minecraft_version: Ok(Default::default()),
                    mod_loader_game_version_id: Ok(Default::default()),
                    mod_loader_game_version_status: Ok(Default::default()),
                    mod_loader_game_version_type_id: Ok(Default::default()),
                    mod_loader_game_version_type_status: Ok(Default::default()),
                    name: Ok(Default::default()),
                    recommended: Ok(Default::default()),
                    type_: Ok(Default::default()),
                    version_json: Ok(Default::default()),
                }
            }
        }
        impl MinecraftModLoaderVersion {
            pub fn additional_files_json<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.additional_files_json = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for additional_files_json: {e}"
                        )
                    });
                self
            }
            pub fn approved<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.approved = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for approved: {e}")
                    });
                self
            }
            pub fn date_modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.date_modified = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_modified: {e}")
                    });
                self
            }
            pub fn download_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.download_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for download_url: {e}")
                    });
                self
            }
            pub fn filename<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.filename = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for filename: {e}")
                    });
                self
            }
            pub fn forge_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.forge_version = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for forge_version: {e}")
                    });
                self
            }
            pub fn game_version_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_id: {e}"
                        )
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn install_method<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.install_method = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for install_method: {e}"
                        )
                    });
                self
            }
            pub fn install_profile_json<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.install_profile_json = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for install_profile_json: {e}"
                        )
                    });
                self
            }
            pub fn latest<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.latest = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for latest: {e}")
                    });
                self
            }
            pub fn libraries_install_location<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.libraries_install_location = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for libraries_install_location: {e}"
                        )
                    });
                self
            }
            pub fn maven_version_string<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.maven_version_string = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for maven_version_string: {e}"
                        )
                    });
                self
            }
            pub fn mc_game_version_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mc_game_version_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for mc_game_version_id: {e}"
                        )
                    });
                self
            }
            pub fn mc_game_version_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mc_game_version_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for mc_game_version_status: {e}"
                        )
                    });
                self
            }
            pub fn mc_game_version_type_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mc_game_version_type_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for mc_game_version_type_id: {e}"
                        )
                    });
                self
            }
            pub fn mc_game_version_type_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mc_game_version_type_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for mc_game_version_type_status: {e}"
                        )
                    });
                self
            }
            pub fn minecraft_game_version_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.minecraft_game_version_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for minecraft_game_version_id: {e}"
                        )
                    });
                self
            }
            pub fn minecraft_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.minecraft_version = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for minecraft_version: {e}"
                        )
                    });
                self
            }
            pub fn mod_loader_game_version_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_loader_game_version_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for mod_loader_game_version_id: {e}"
                        )
                    });
                self
            }
            pub fn mod_loader_game_version_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_loader_game_version_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for mod_loader_game_version_status: {e}"
                        )
                    });
                self
            }
            pub fn mod_loader_game_version_type_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_loader_game_version_type_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for mod_loader_game_version_type_id: {e}"
                        )
                    });
                self
            }
            pub fn mod_loader_game_version_type_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_loader_game_version_type_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for mod_loader_game_version_type_status: {e}"
                        )
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn recommended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.recommended = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for recommended: {e}")
                    });
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ModLoaderType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for type_: {e}")
                    });
                self
            }
            pub fn version_json<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.version_json = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_json: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<MinecraftModLoaderVersion>
        for super::MinecraftModLoaderVersion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MinecraftModLoaderVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    additional_files_json: value.additional_files_json?,
                    approved: value.approved?,
                    date_modified: value.date_modified?,
                    download_url: value.download_url?,
                    filename: value.filename?,
                    forge_version: value.forge_version?,
                    game_version_id: value.game_version_id?,
                    id: value.id?,
                    install_method: value.install_method?,
                    install_profile_json: value.install_profile_json?,
                    latest: value.latest?,
                    libraries_install_location: value.libraries_install_location?,
                    maven_version_string: value.maven_version_string?,
                    mc_game_version_id: value.mc_game_version_id?,
                    mc_game_version_status: value.mc_game_version_status?,
                    mc_game_version_type_id: value.mc_game_version_type_id?,
                    mc_game_version_type_status: value.mc_game_version_type_status?,
                    minecraft_game_version_id: value.minecraft_game_version_id?,
                    minecraft_version: value.minecraft_version?,
                    mod_loader_game_version_id: value.mod_loader_game_version_id?,
                    mod_loader_game_version_status: value
                        .mod_loader_game_version_status?,
                    mod_loader_game_version_type_id: value
                        .mod_loader_game_version_type_id?,
                    mod_loader_game_version_type_status: value
                        .mod_loader_game_version_type_status?,
                    name: value.name?,
                    recommended: value.recommended?,
                    type_: value.type_?,
                    version_json: value.version_json?,
                })
            }
        }
        impl ::std::convert::From<super::MinecraftModLoaderVersion>
        for MinecraftModLoaderVersion {
            fn from(value: super::MinecraftModLoaderVersion) -> Self {
                Self {
                    additional_files_json: Ok(value.additional_files_json),
                    approved: Ok(value.approved),
                    date_modified: Ok(value.date_modified),
                    download_url: Ok(value.download_url),
                    filename: Ok(value.filename),
                    forge_version: Ok(value.forge_version),
                    game_version_id: Ok(value.game_version_id),
                    id: Ok(value.id),
                    install_method: Ok(value.install_method),
                    install_profile_json: Ok(value.install_profile_json),
                    latest: Ok(value.latest),
                    libraries_install_location: Ok(value.libraries_install_location),
                    maven_version_string: Ok(value.maven_version_string),
                    mc_game_version_id: Ok(value.mc_game_version_id),
                    mc_game_version_status: Ok(value.mc_game_version_status),
                    mc_game_version_type_id: Ok(value.mc_game_version_type_id),
                    mc_game_version_type_status: Ok(value.mc_game_version_type_status),
                    minecraft_game_version_id: Ok(value.minecraft_game_version_id),
                    minecraft_version: Ok(value.minecraft_version),
                    mod_loader_game_version_id: Ok(value.mod_loader_game_version_id),
                    mod_loader_game_version_status: Ok(
                        value.mod_loader_game_version_status,
                    ),
                    mod_loader_game_version_type_id: Ok(
                        value.mod_loader_game_version_type_id,
                    ),
                    mod_loader_game_version_type_status: Ok(
                        value.mod_loader_game_version_type_status,
                    ),
                    name: Ok(value.name),
                    recommended: Ok(value.recommended),
                    type_: Ok(value.type_),
                    version_json: Ok(value.version_json),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Mod {
            allow_mod_distribution: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            authors: ::std::result::Result<
                ::std::vec::Vec<super::ModAuthor>,
                ::std::string::String,
            >,
            categories: ::std::result::Result<
                ::std::vec::Vec<super::Category>,
                ::std::string::String,
            >,
            class_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            date_created: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            date_modified: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            date_released: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            download_count: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            game_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            game_popularity_rank: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            is_available: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            is_featured: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            latest_early_access_files_indexes: ::std::result::Result<
                ::std::vec::Vec<super::FileIndex>,
                ::std::string::String,
            >,
            latest_files: ::std::result::Result<
                ::std::vec::Vec<super::File>,
                ::std::string::String,
            >,
            latest_files_indexes: ::std::result::Result<
                ::std::vec::Vec<super::FileIndex>,
                ::std::string::String,
            >,
            links: ::std::result::Result<
                ::std::option::Option<super::ModLinks>,
                ::std::string::String,
            >,
            logo: ::std::result::Result<
                ::std::option::Option<super::ModAsset>,
                ::std::string::String,
            >,
            main_file_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            primary_category_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            rating: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            screenshots: ::std::result::Result<
                ::std::vec::Vec<super::ModAsset>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            summary: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            thumbs_up_count: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for Mod {
            fn default() -> Self {
                Self {
                    allow_mod_distribution: Ok(Default::default()),
                    authors: Ok(Default::default()),
                    categories: Ok(Default::default()),
                    class_id: Ok(Default::default()),
                    date_created: Ok(Default::default()),
                    date_modified: Ok(Default::default()),
                    date_released: Ok(Default::default()),
                    download_count: Ok(Default::default()),
                    game_id: Ok(Default::default()),
                    game_popularity_rank: Ok(Default::default()),
                    id: Ok(Default::default()),
                    is_available: Ok(Default::default()),
                    is_featured: Ok(Default::default()),
                    latest_early_access_files_indexes: Ok(Default::default()),
                    latest_files: Ok(Default::default()),
                    latest_files_indexes: Ok(Default::default()),
                    links: Ok(Default::default()),
                    logo: Ok(Default::default()),
                    main_file_id: Ok(Default::default()),
                    name: Ok(Default::default()),
                    primary_category_id: Ok(Default::default()),
                    rating: Ok(Default::default()),
                    screenshots: Ok(Default::default()),
                    slug: Ok(Default::default()),
                    status: Ok(Default::default()),
                    summary: Ok(Default::default()),
                    thumbs_up_count: Ok(Default::default()),
                }
            }
        }
        impl Mod {
            pub fn allow_mod_distribution<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.allow_mod_distribution = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for allow_mod_distribution: {e}"
                        )
                    });
                self
            }
            pub fn authors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ModAuthor>>,
                T::Error: ::std::fmt::Display,
            {
                self.authors = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for authors: {e}")
                    });
                self
            }
            pub fn categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Category>>,
                T::Error: ::std::fmt::Display,
            {
                self.categories = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for categories: {e}")
                    });
                self
            }
            pub fn class_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.class_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for class_id: {e}")
                    });
                self
            }
            pub fn date_created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.date_created = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_created: {e}")
                    });
                self
            }
            pub fn date_modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.date_modified = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_modified: {e}")
                    });
                self
            }
            pub fn date_released<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.date_released = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_released: {e}")
                    });
                self
            }
            pub fn download_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.download_count = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for download_count: {e}"
                        )
                    });
                self
            }
            pub fn game_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_id: {e}")
                    });
                self
            }
            pub fn game_popularity_rank<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_popularity_rank = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_popularity_rank: {e}"
                        )
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn is_available<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_available = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for is_available: {e}")
                    });
                self
            }
            pub fn is_featured<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_featured = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for is_featured: {e}")
                    });
                self
            }
            pub fn latest_early_access_files_indexes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::FileIndex>>,
                T::Error: ::std::fmt::Display,
            {
                self.latest_early_access_files_indexes = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for latest_early_access_files_indexes: {e}"
                        )
                    });
                self
            }
            pub fn latest_files<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::File>>,
                T::Error: ::std::fmt::Display,
            {
                self.latest_files = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for latest_files: {e}")
                    });
                self
            }
            pub fn latest_files_indexes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::FileIndex>>,
                T::Error: ::std::fmt::Display,
            {
                self.latest_files_indexes = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for latest_files_indexes: {e}"
                        )
                    });
                self
            }
            pub fn links<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ModLinks>>,
                T::Error: ::std::fmt::Display,
            {
                self.links = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for links: {e}")
                    });
                self
            }
            pub fn logo<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ModAsset>>,
                T::Error: ::std::fmt::Display,
            {
                self.logo = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for logo: {e}")
                    });
                self
            }
            pub fn main_file_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.main_file_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for main_file_id: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn primary_category_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.primary_category_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for primary_category_id: {e}"
                        )
                    });
                self
            }
            pub fn rating<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.rating = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for rating: {e}")
                    });
                self
            }
            pub fn screenshots<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ModAsset>>,
                T::Error: ::std::fmt::Display,
            {
                self.screenshots = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for screenshots: {e}")
                    });
                self
            }
            pub fn slug<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.slug = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for slug: {e}")
                    });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for status: {e}")
                    });
                self
            }
            pub fn summary<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.summary = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for summary: {e}")
                    });
                self
            }
            pub fn thumbs_up_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.thumbs_up_count = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for thumbs_up_count: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<Mod> for super::Mod {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Mod,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allow_mod_distribution: value.allow_mod_distribution?,
                    authors: value.authors?,
                    categories: value.categories?,
                    class_id: value.class_id?,
                    date_created: value.date_created?,
                    date_modified: value.date_modified?,
                    date_released: value.date_released?,
                    download_count: value.download_count?,
                    game_id: value.game_id?,
                    game_popularity_rank: value.game_popularity_rank?,
                    id: value.id?,
                    is_available: value.is_available?,
                    is_featured: value.is_featured?,
                    latest_early_access_files_indexes: value
                        .latest_early_access_files_indexes?,
                    latest_files: value.latest_files?,
                    latest_files_indexes: value.latest_files_indexes?,
                    links: value.links?,
                    logo: value.logo?,
                    main_file_id: value.main_file_id?,
                    name: value.name?,
                    primary_category_id: value.primary_category_id?,
                    rating: value.rating?,
                    screenshots: value.screenshots?,
                    slug: value.slug?,
                    status: value.status?,
                    summary: value.summary?,
                    thumbs_up_count: value.thumbs_up_count?,
                })
            }
        }
        impl ::std::convert::From<super::Mod> for Mod {
            fn from(value: super::Mod) -> Self {
                Self {
                    allow_mod_distribution: Ok(value.allow_mod_distribution),
                    authors: Ok(value.authors),
                    categories: Ok(value.categories),
                    class_id: Ok(value.class_id),
                    date_created: Ok(value.date_created),
                    date_modified: Ok(value.date_modified),
                    date_released: Ok(value.date_released),
                    download_count: Ok(value.download_count),
                    game_id: Ok(value.game_id),
                    game_popularity_rank: Ok(value.game_popularity_rank),
                    id: Ok(value.id),
                    is_available: Ok(value.is_available),
                    is_featured: Ok(value.is_featured),
                    latest_early_access_files_indexes: Ok(
                        value.latest_early_access_files_indexes,
                    ),
                    latest_files: Ok(value.latest_files),
                    latest_files_indexes: Ok(value.latest_files_indexes),
                    links: Ok(value.links),
                    logo: Ok(value.logo),
                    main_file_id: Ok(value.main_file_id),
                    name: Ok(value.name),
                    primary_category_id: Ok(value.primary_category_id),
                    rating: Ok(value.rating),
                    screenshots: Ok(value.screenshots),
                    slug: Ok(value.slug),
                    status: Ok(value.status),
                    summary: Ok(value.summary),
                    thumbs_up_count: Ok(value.thumbs_up_count),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ModAsset {
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            mod_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            thumbnail_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ModAsset {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    mod_id: Ok(Default::default()),
                    thumbnail_url: Ok(Default::default()),
                    title: Ok(Default::default()),
                    url: Ok(Default::default()),
                }
            }
        }
        impl ModAsset {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for description: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn mod_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.mod_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for mod_id: {e}")
                    });
                self
            }
            pub fn thumbnail_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.thumbnail_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for thumbnail_url: {e}")
                    });
                self
            }
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for title: {e}")
                    });
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for url: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<ModAsset> for super::ModAsset {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ModAsset,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    id: value.id?,
                    mod_id: value.mod_id?,
                    thumbnail_url: value.thumbnail_url?,
                    title: value.title?,
                    url: value.url?,
                })
            }
        }
        impl ::std::convert::From<super::ModAsset> for ModAsset {
            fn from(value: super::ModAsset) -> Self {
                Self {
                    description: Ok(value.description),
                    id: Ok(value.id),
                    mod_id: Ok(value.mod_id),
                    thumbnail_url: Ok(value.thumbnail_url),
                    title: Ok(value.title),
                    url: Ok(value.url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ModAuthor {
            id: ::std::result::Result<::std::option::Option<i32>, ::std::string::String>,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ModAuthor {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                    url: Ok(Default::default()),
                }
            }
        }
        impl ModAuthor {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for url: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<ModAuthor> for super::ModAuthor {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ModAuthor,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                    url: value.url?,
                })
            }
        }
        impl ::std::convert::From<super::ModAuthor> for ModAuthor {
            fn from(value: super::ModAuthor) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                    url: Ok(value.url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ModLinks {
            issues_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            source_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            website_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            wiki_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ModLinks {
            fn default() -> Self {
                Self {
                    issues_url: Ok(Default::default()),
                    source_url: Ok(Default::default()),
                    website_url: Ok(Default::default()),
                    wiki_url: Ok(Default::default()),
                }
            }
        }
        impl ModLinks {
            pub fn issues_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.issues_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for issues_url: {e}")
                    });
                self
            }
            pub fn source_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.source_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for source_url: {e}")
                    });
                self
            }
            pub fn website_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.website_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for website_url: {e}")
                    });
                self
            }
            pub fn wiki_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.wiki_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for wiki_url: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<ModLinks> for super::ModLinks {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ModLinks,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    issues_url: value.issues_url?,
                    source_url: value.source_url?,
                    website_url: value.website_url?,
                    wiki_url: value.wiki_url?,
                })
            }
        }
        impl ::std::convert::From<super::ModLinks> for ModLinks {
            fn from(value: super::ModLinks) -> Self {
                Self {
                    issues_url: Ok(value.issues_url),
                    source_url: Ok(value.source_url),
                    website_url: Ok(value.website_url),
                    wiki_url: Ok(value.wiki_url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Pagination {
            index: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            page_size: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            result_count: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
            total_count: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for Pagination {
            fn default() -> Self {
                Self {
                    index: Ok(Default::default()),
                    page_size: Ok(Default::default()),
                    result_count: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }
        impl Pagination {
            pub fn index<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.index = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for index: {e}")
                    });
                self
            }
            pub fn page_size<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.page_size = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for page_size: {e}")
                    });
                self
            }
            pub fn result_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_count = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for result_count: {e}")
                    });
                self
            }
            pub fn total_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_count = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for total_count: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<Pagination> for super::Pagination {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Pagination,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    index: value.index?,
                    page_size: value.page_size?,
                    result_count: value.result_count?,
                    total_count: value.total_count?,
                })
            }
        }
        impl ::std::convert::From<super::Pagination> for Pagination {
            fn from(value: super::Pagination) -> Self {
                Self {
                    index: Ok(value.index),
                    page_size: Ok(value.page_size),
                    result_count: Ok(value.result_count),
                    total_count: Ok(value.total_count),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct SearchModsResponse {
            data: ::std::result::Result<
                ::std::vec::Vec<super::Mod>,
                ::std::string::String,
            >,
            pagination: ::std::result::Result<
                ::std::option::Option<super::Pagination>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for SearchModsResponse {
            fn default() -> Self {
                Self {
                    data: Ok(Default::default()),
                    pagination: Ok(Default::default()),
                }
            }
        }
        impl SearchModsResponse {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Mod>>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
            pub fn pagination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Pagination>>,
                T::Error: ::std::fmt::Display,
            {
                self.pagination = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for pagination: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<SearchModsResponse> for super::SearchModsResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SearchModsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    data: value.data?,
                    pagination: value.pagination?,
                })
            }
        }
        impl ::std::convert::From<super::SearchModsResponse> for SearchModsResponse {
            fn from(value: super::SearchModsResponse) -> Self {
                Self {
                    data: Ok(value.data),
                    pagination: Ok(value.pagination),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct SortableGameVersion {
            game_version: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            game_version_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            game_version_padded: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            game_version_release_date: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            game_version_type_id: ::std::result::Result<
                ::std::option::Option<i32>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for SortableGameVersion {
            fn default() -> Self {
                Self {
                    game_version: Ok(Default::default()),
                    game_version_name: Ok(Default::default()),
                    game_version_padded: Ok(Default::default()),
                    game_version_release_date: Ok(Default::default()),
                    game_version_type_id: Ok(Default::default()),
                }
            }
        }
        impl SortableGameVersion {
            pub fn game_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for game_version: {e}")
                    });
                self
            }
            pub fn game_version_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_name = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_name: {e}"
                        )
                    });
                self
            }
            pub fn game_version_padded<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_padded = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_padded: {e}"
                        )
                    });
                self
            }
            pub fn game_version_release_date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_release_date = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_release_date: {e}"
                        )
                    });
                self
            }
            pub fn game_version_type_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i32>>,
                T::Error: ::std::fmt::Display,
            {
                self.game_version_type_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for game_version_type_id: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<SortableGameVersion>
        for super::SortableGameVersion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SortableGameVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    game_version: value.game_version?,
                    game_version_name: value.game_version_name?,
                    game_version_padded: value.game_version_padded?,
                    game_version_release_date: value.game_version_release_date?,
                    game_version_type_id: value.game_version_type_id?,
                })
            }
        }
        impl ::std::convert::From<super::SortableGameVersion> for SortableGameVersion {
            fn from(value: super::SortableGameVersion) -> Self {
                Self {
                    game_version: Ok(value.game_version),
                    game_version_name: Ok(value.game_version_name),
                    game_version_padded: Ok(value.game_version_padded),
                    game_version_release_date: Ok(value.game_version_release_date),
                    game_version_type_id: Ok(value.game_version_type_id),
                }
            }
        }
    }
    /// Error types.
    pub mod error {
        /// Error from a `TryFrom` or `FromStr` implementation.
        pub struct ConversionError(::std::borrow::Cow<'static, str>);
        impl ::std::error::Error for ConversionError {}
        impl ::std::fmt::Display for ConversionError {
            fn fmt(
                &self,
                f: &mut ::std::fmt::Formatter<'_>,
            ) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }
        impl ::std::fmt::Debug for ConversionError {
            fn fmt(
                &self,
                f: &mut ::std::fmt::Formatter<'_>,
            ) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Debug::fmt(&self.0, f)
            }
        }
        impl From<&'static str> for ConversionError {
            fn from(value: &'static str) -> Self {
                Self(value.into())
            }
        }
        impl From<String> for ConversionError {
            fn from(value: String) -> Self {
                Self(value.into())
            }
        }
    }
}
#[derive(Clone, Debug)]
/**Client for CurseForge API

The CurseForge API provides access to game mods, addons, files, and related resources. It supports searching, retrieving mod details, file management, fingerprint matching, and Minecraft-specific endpoints.

Version: 1.0.0*/
pub struct Client {
    pub(crate) baseurl: String,
    pub(crate) client: reqwest::Client,
}
impl Client {
    /// Create a new client.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `reqwest::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    ///
    /// Returns an error if the `reqwest::Client` cannot be built,
    /// for example when the TLS backend fails to initialize.
    pub fn new(baseurl: &str) -> Result<Self, reqwest::Error> {
        #[cfg(not(target_arch = "wasm32"))]
        let client = {
            let dur = ::std::time::Duration::from_secs(15u64);
            reqwest::ClientBuilder::new().connect_timeout(dur).timeout(dur)
        };
        #[cfg(target_arch = "wasm32")]
        let client = reqwest::ClientBuilder::new();
        Ok(Self::new_with_client(baseurl, client.build()?))
    }
    /// Construct a new client with an existing `reqwest::Client`,
    /// allowing more control over its configuration.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `reqwest::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new_with_client(baseurl: &str, client: reqwest::Client) -> Self {
        Self {
            baseurl: baseurl.to_string(),
            client,
        }
    }
}
impl ClientInfo<()> for Client {
    fn api_version() -> &'static str {
        "1.0.0"
    }
    fn baseurl(&self) -> &str {
        self.baseurl.as_str()
    }
    fn client(&self) -> &reqwest::Client {
        &self.client
    }
    fn inner(&self) -> &() {
        &()
    }
}
impl ClientHooks<()> for &Client {}
impl Client {
    /**Get Games

Retrieve all games accessible via the API key.

Sends a `GET` request to `/v1/games`

Arguments:
- `index`: Pagination index (0-based).
- `page_size`: Number of results per page (max 50).
```ignore
let response = client.get_games()
    .index(index)
    .page_size(page_size)
    .send()
    .await;
```*/
    pub fn get_games(&self) -> builder::GetGames<'_> {
        builder::GetGames::new(self)
    }
    /**Get Game

Fetch a single game by its ID.

Sends a `GET` request to `/v1/games/{gameId}`

Arguments:
- `game_id`: The game ID.
```ignore
let response = client.get_game()
    .game_id(game_id)
    .send()
    .await;
```*/
    pub fn get_game(&self) -> builder::GetGame<'_> {
        builder::GetGame::new(self)
    }
    /**Get Versions

Get available versions for a game (V1).

Sends a `GET` request to `/v1/games/{gameId}/versions`

```ignore
let response = client.get_versions()
    .game_id(game_id)
    .send()
    .await;
```*/
    pub fn get_versions(&self) -> builder::GetVersions<'_> {
        builder::GetVersions::new(self)
    }
    /**Get Versions V2

Get available versions for a game with enhanced data (V2).

Sends a `GET` request to `/v2/games/{gameId}/versions`

```ignore
let response = client.get_versions_v2()
    .game_id(game_id)
    .send()
    .await;
```*/
    pub fn get_versions_v2(&self) -> builder::GetVersionsV2<'_> {
        builder::GetVersionsV2::new(self)
    }
    /**Get Version Types

List version types for a game.

Sends a `GET` request to `/v1/games/{gameId}/version-types`

```ignore
let response = client.get_version_types()
    .game_id(game_id)
    .send()
    .await;
```*/
    pub fn get_version_types(&self) -> builder::GetVersionTypes<'_> {
        builder::GetVersionTypes::new(self)
    }
    /**Get Categories

Retrieve categories, filtered by game or class ID.

Sends a `GET` request to `/v1/categories`

Arguments:
- `class_id`: Filter by class ID.
- `classes_only`: Return only class categories.
- `game_id`: Filter by game ID.
```ignore
let response = client.get_categories()
    .class_id(class_id)
    .classes_only(classes_only)
    .game_id(game_id)
    .send()
    .await;
```*/
    pub fn get_categories(&self) -> builder::GetCategories<'_> {
        builder::GetCategories::new(self)
    }
    /**Search Mods

Search mods with multiple filter options.

Sends a `GET` request to `/v1/mods/search`

Arguments:
- `author_id`: Filter by author membership.
- `category_id`: Filter by category ID.
- `category_ids`: Comma-separated list of category IDs (max 10).
- `class_id`: Filter by section/class ID.
- `game_id`: Filter by game ID.
- `game_version`: Filter by game version string.
- `game_version_type_id`: Filter by version type ID.
- `game_versions`: Comma-separated game versions (max 4).
- `index`: Pagination index (0-based).
- `mod_loader_type`: Filter by mod loader type.
- `mod_loader_types`: Comma-separated mod loader types (max 5).
- `page_size`: Results per page (max 50).
- `primary_author_id`: Filter by primary author/owner.
- `search_filter`: Free text search filter for mod names and authors.
- `slug`: Filter by slug.
- `sort_field`: Sort field.
- `sort_order`: Sort order.
```ignore
let response = client.search_mods()
    .author_id(author_id)
    .category_id(category_id)
    .category_ids(category_ids)
    .class_id(class_id)
    .game_id(game_id)
    .game_version(game_version)
    .game_version_type_id(game_version_type_id)
    .game_versions(game_versions)
    .index(index)
    .mod_loader_type(mod_loader_type)
    .mod_loader_types(mod_loader_types)
    .page_size(page_size)
    .primary_author_id(primary_author_id)
    .search_filter(search_filter)
    .slug(slug)
    .sort_field(sort_field)
    .sort_order(sort_order)
    .send()
    .await;
```*/
    pub fn search_mods(&self) -> builder::SearchMods<'_> {
        builder::SearchMods::new(self)
    }
    /**Get Mod

Get a single mod by its ID.

Sends a `GET` request to `/v1/mods/{modId}`

Arguments:
- `mod_id`: The mod ID.
```ignore
let response = client.get_mod()
    .mod_id(mod_id)
    .send()
    .await;
```*/
    pub fn get_mod(&self) -> builder::GetMod<'_> {
        builder::GetMod::new(self)
    }
    /**Get Mods

Retrieve multiple mods by ID list.

Sends a `POST` request to `/v1/mods`

```ignore
let response = client.get_mods()
    .body(body)
    .send()
    .await;
```*/
    pub fn get_mods(&self) -> builder::GetMods<'_> {
        builder::GetMods::new(self)
    }
    /**Get Featured Mods

Get featured, popular, and recently updated mods.

Sends a `POST` request to `/v1/mods/featured`

```ignore
let response = client.get_featured_mods()
    .body(body)
    .send()
    .await;
```*/
    pub fn get_featured_mods(&self) -> builder::GetFeaturedMods<'_> {
        builder::GetFeaturedMods::new(self)
    }
    /**Get Mod Description

Fetch the full mod description in HTML.

Sends a `GET` request to `/v1/mods/{modId}/description`

```ignore
let response = client.get_mod_description()
    .mod_id(mod_id)
    .send()
    .await;
```*/
    pub fn get_mod_description(&self) -> builder::GetModDescription<'_> {
        builder::GetModDescription::new(self)
    }
    /**Get Mod File

Get a specific file for a mod.

Sends a `GET` request to `/v1/mods/{modId}/files/{fileId}`

```ignore
let response = client.get_mod_file()
    .mod_id(mod_id)
    .file_id(file_id)
    .send()
    .await;
```*/
    pub fn get_mod_file(&self) -> builder::GetModFile<'_> {
        builder::GetModFile::new(self)
    }
    /**Get Mod Files

List all files for a mod.

Sends a `GET` request to `/v1/mods/{modId}/files`

Arguments:
- `mod_id`
- `game_version`: Filter by game version.
- `game_version_type_id`: Filter by version type.
- `index`
- `mod_loader_type`: Filter by mod loader.
- `page_size`
```ignore
let response = client.get_mod_files()
    .mod_id(mod_id)
    .game_version(game_version)
    .game_version_type_id(game_version_type_id)
    .index(index)
    .mod_loader_type(mod_loader_type)
    .page_size(page_size)
    .send()
    .await;
```*/
    pub fn get_mod_files(&self) -> builder::GetModFiles<'_> {
        builder::GetModFiles::new(self)
    }
    /**Get Mod File Changelog

Access the changelog for a specific mod file.

Sends a `GET` request to `/v1/mods/{modId}/files/{fileId}/changelog`

```ignore
let response = client.get_mod_file_changelog()
    .mod_id(mod_id)
    .file_id(file_id)
    .send()
    .await;
```*/
    pub fn get_mod_file_changelog(&self) -> builder::GetModFileChangelog<'_> {
        builder::GetModFileChangelog::new(self)
    }
    /**Get Mod File Download URL

Obtain the download URL for a specific mod file.

Sends a `GET` request to `/v1/mods/{modId}/files/{fileId}/download-url`

```ignore
let response = client.get_mod_file_download_url()
    .mod_id(mod_id)
    .file_id(file_id)
    .send()
    .await;
```*/
    pub fn get_mod_file_download_url(&self) -> builder::GetModFileDownloadUrl<'_> {
        builder::GetModFileDownloadUrl::new(self)
    }
    /**Get Files

Retrieve multiple files by file ID list.

Sends a `POST` request to `/v1/files`

```ignore
let response = client.get_files()
    .body(body)
    .send()
    .await;
```*/
    pub fn get_files(&self) -> builder::GetFiles<'_> {
        builder::GetFiles::new(self)
    }
    /**Get Fingerprint Matches

Match fingerprints to find exact and partial file matches.

Sends a `POST` request to `/v1/fingerprints`

```ignore
let response = client.get_fingerprint_matches()
    .body(body)
    .send()
    .await;
```*/
    pub fn get_fingerprint_matches(&self) -> builder::GetFingerprintMatches<'_> {
        builder::GetFingerprintMatches::new(self)
    }
    /**Get Fuzzy Fingerprint Matches

Perform fuzzy fingerprint matching.

Sends a `POST` request to `/v1/fingerprints/fuzzy`

```ignore
let response = client.get_fingerprint_fuzzy_matches()
    .body(body)
    .send()
    .await;
```*/
    pub fn get_fingerprint_fuzzy_matches(
        &self,
    ) -> builder::GetFingerprintFuzzyMatches<'_> {
        builder::GetFingerprintFuzzyMatches::new(self)
    }
    /**Get Minecraft Versions

List all available Minecraft versions.

Sends a `GET` request to `/v1/minecraft/version`

```ignore
let response = client.get_minecraft_versions()
    .send()
    .await;
```*/
    pub fn get_minecraft_versions(&self) -> builder::GetMinecraftVersions<'_> {
        builder::GetMinecraftVersions::new(self)
    }
    /**Get Specific Minecraft Version

Get details for a specific Minecraft version.

Sends a `GET` request to `/v1/minecraft/version/{gameVersionString}`

```ignore
let response = client.get_specific_minecraft_version()
    .game_version_string(game_version_string)
    .send()
    .await;
```*/
    pub fn get_specific_minecraft_version(
        &self,
    ) -> builder::GetSpecificMinecraftVersion<'_> {
        builder::GetSpecificMinecraftVersion::new(self)
    }
    /**Get Minecraft Mod Loaders

List available Minecraft mod loaders.

Sends a `GET` request to `/v1/minecraft/modloader`

Arguments:
- `include_all`: Include all mod loaders.
- `version`: Filter by Minecraft version.
```ignore
let response = client.get_minecraft_mod_loaders()
    .include_all(include_all)
    .version(version)
    .send()
    .await;
```*/
    pub fn get_minecraft_mod_loaders(&self) -> builder::GetMinecraftModLoaders<'_> {
        builder::GetMinecraftModLoaders::new(self)
    }
    /**Get Specific Minecraft Mod Loader

Get details for a specific Minecraft mod loader.

Sends a `GET` request to `/v1/minecraft/modloader/{modLoaderName}`

```ignore
let response = client.get_specific_minecraft_mod_loader()
    .mod_loader_name(mod_loader_name)
    .send()
    .await;
```*/
    pub fn get_specific_minecraft_mod_loader(
        &self,
    ) -> builder::GetSpecificMinecraftModLoader<'_> {
        builder::GetSpecificMinecraftModLoader::new(self)
    }
}
/// Types for composing operation parameters.
#[allow(clippy::all)]
pub mod builder {
    use super::types;
    #[allow(unused_imports)]
    use super::{
        encode_path, ByteStream, ClientInfo, ClientHooks, Error, OperationInfo,
        QueryParam, RequestBuilderExt, ResponseValue,
    };
    /**Builder for [`Client::get_games`]

[`Client::get_games`]: super::Client::get_games*/
    #[derive(Debug, Clone)]
    pub struct GetGames<'a> {
        client: &'a super::Client,
        index: Result<Option<i32>, String>,
        page_size: Result<Option<i32>, String>,
    }
    impl<'a> GetGames<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                index: Ok(None),
                page_size: Ok(None),
            }
        }
        pub fn index<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.index = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for index failed".to_string());
            self
        }
        pub fn page_size<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.page_size = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for page_size failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/games`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetGamesResponse>, Error<()>> {
            let Self { client, index, page_size } = self;
            let index = index.map_err(Error::InvalidRequest)?;
            let page_size = page_size.map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/games", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&QueryParam::new("index", &index))
                .query(&QueryParam::new("pageSize", &page_size))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_games",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_game`]

[`Client::get_game`]: super::Client::get_game*/
    #[derive(Debug, Clone)]
    pub struct GetGame<'a> {
        client: &'a super::Client,
        game_id: Result<i32, String>,
    }
    impl<'a> GetGame<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                game_id: Err("game_id was not initialized".to_string()),
            }
        }
        pub fn game_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.game_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for game_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/games/{gameId}`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetGameResponse>, Error<()>> {
            let Self { client, game_id } = self;
            let game_id = game_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/games/{}", client.baseurl, encode_path(& game_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_game",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_versions`]

[`Client::get_versions`]: super::Client::get_versions*/
    #[derive(Debug, Clone)]
    pub struct GetVersions<'a> {
        client: &'a super::Client,
        game_id: Result<i32, String>,
    }
    impl<'a> GetVersions<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                game_id: Err("game_id was not initialized".to_string()),
            }
        }
        pub fn game_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.game_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for game_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/games/{gameId}/versions`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetVersionsResponse>, Error<()>> {
            let Self { client, game_id } = self;
            let game_id = game_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/games/{}/versions", client.baseurl, encode_path(& game_id
                .to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_versions",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_versions_v2`]

[`Client::get_versions_v2`]: super::Client::get_versions_v2*/
    #[derive(Debug, Clone)]
    pub struct GetVersionsV2<'a> {
        client: &'a super::Client,
        game_id: Result<i32, String>,
    }
    impl<'a> GetVersionsV2<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                game_id: Err("game_id was not initialized".to_string()),
            }
        }
        pub fn game_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.game_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for game_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v2/games/{gameId}/versions`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetVersionsV2Response>, Error<()>> {
            let Self { client, game_id } = self;
            let game_id = game_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v2/games/{}/versions", client.baseurl, encode_path(& game_id
                .to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_versions_v2",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_version_types`]

[`Client::get_version_types`]: super::Client::get_version_types*/
    #[derive(Debug, Clone)]
    pub struct GetVersionTypes<'a> {
        client: &'a super::Client,
        game_id: Result<i32, String>,
    }
    impl<'a> GetVersionTypes<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                game_id: Err("game_id was not initialized".to_string()),
            }
        }
        pub fn game_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.game_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for game_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/games/{gameId}/version-types`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetVersionTypesResponse>, Error<()>> {
            let Self { client, game_id } = self;
            let game_id = game_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/games/{}/version-types", client.baseurl, encode_path(& game_id
                .to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_version_types",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_categories`]

[`Client::get_categories`]: super::Client::get_categories*/
    #[derive(Debug, Clone)]
    pub struct GetCategories<'a> {
        client: &'a super::Client,
        class_id: Result<Option<i32>, String>,
        classes_only: Result<Option<bool>, String>,
        game_id: Result<i32, String>,
    }
    impl<'a> GetCategories<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                class_id: Ok(None),
                classes_only: Ok(None),
                game_id: Err("game_id was not initialized".to_string()),
            }
        }
        pub fn class_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.class_id = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for class_id failed".to_string());
            self
        }
        pub fn classes_only<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.classes_only = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `bool` for classes_only failed".to_string());
            self
        }
        pub fn game_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.game_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for game_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/categories`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetCategoriesResponse>, Error<()>> {
            let Self { client, class_id, classes_only, game_id } = self;
            let class_id = class_id.map_err(Error::InvalidRequest)?;
            let classes_only = classes_only.map_err(Error::InvalidRequest)?;
            let game_id = game_id.map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/categories", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&QueryParam::new("classId", &class_id))
                .query(&QueryParam::new("classesOnly", &classes_only))
                .query(&QueryParam::new("gameId", &game_id))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_categories",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::search_mods`]

[`Client::search_mods`]: super::Client::search_mods*/
    #[derive(Debug, Clone)]
    pub struct SearchMods<'a> {
        client: &'a super::Client,
        author_id: Result<Option<i32>, String>,
        category_id: Result<Option<i32>, String>,
        category_ids: Result<Option<::std::string::String>, String>,
        class_id: Result<Option<i32>, String>,
        game_id: Result<i32, String>,
        game_version: Result<Option<::std::string::String>, String>,
        game_version_type_id: Result<Option<i32>, String>,
        game_versions: Result<Option<::std::string::String>, String>,
        index: Result<Option<i32>, String>,
        mod_loader_type: Result<Option<types::ModLoaderType>, String>,
        mod_loader_types: Result<Option<::std::string::String>, String>,
        page_size: Result<Option<i32>, String>,
        primary_author_id: Result<Option<i32>, String>,
        search_filter: Result<Option<::std::string::String>, String>,
        slug: Result<Option<::std::string::String>, String>,
        sort_field: Result<Option<types::ModsSearchSortField>, String>,
        sort_order: Result<Option<types::SortOrder>, String>,
    }
    impl<'a> SearchMods<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                author_id: Ok(None),
                category_id: Ok(None),
                category_ids: Ok(None),
                class_id: Ok(None),
                game_id: Err("game_id was not initialized".to_string()),
                game_version: Ok(None),
                game_version_type_id: Ok(None),
                game_versions: Ok(None),
                index: Ok(None),
                mod_loader_type: Ok(None),
                mod_loader_types: Ok(None),
                page_size: Ok(None),
                primary_author_id: Ok(None),
                search_filter: Ok(None),
                slug: Ok(None),
                sort_field: Ok(None),
                sort_order: Ok(None),
            }
        }
        pub fn author_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.author_id = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for author_id failed".to_string());
            self
        }
        pub fn category_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.category_id = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for category_id failed".to_string());
            self
        }
        pub fn category_ids<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.category_ids = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for category_ids failed"
                        .to_string()
                });
            self
        }
        pub fn class_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.class_id = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for class_id failed".to_string());
            self
        }
        pub fn game_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.game_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for game_id failed".to_string());
            self
        }
        pub fn game_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.game_version = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for game_version failed"
                        .to_string()
                });
            self
        }
        pub fn game_version_type_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.game_version_type_id = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `i32` for game_version_type_id failed".to_string()
                });
            self
        }
        pub fn game_versions<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.game_versions = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for game_versions failed"
                        .to_string()
                });
            self
        }
        pub fn index<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.index = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for index failed".to_string());
            self
        }
        pub fn mod_loader_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ModLoaderType>,
        {
            self.mod_loader_type = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `ModLoaderType` for mod_loader_type failed"
                        .to_string()
                });
            self
        }
        pub fn mod_loader_types<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.mod_loader_types = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for mod_loader_types failed"
                        .to_string()
                });
            self
        }
        pub fn page_size<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.page_size = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for page_size failed".to_string());
            self
        }
        pub fn primary_author_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.primary_author_id = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `i32` for primary_author_id failed".to_string()
                });
            self
        }
        pub fn search_filter<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.search_filter = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for search_filter failed"
                        .to_string()
                });
            self
        }
        pub fn slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.slug = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for slug failed"
                        .to_string()
                });
            self
        }
        pub fn sort_field<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ModsSearchSortField>,
        {
            self.sort_field = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `ModsSearchSortField` for sort_field failed"
                        .to_string()
                });
            self
        }
        pub fn sort_order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SortOrder>,
        {
            self.sort_order = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `SortOrder` for sort_order failed".to_string()
                });
            self
        }
        ///Sends a `GET` request to `/v1/mods/search`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::SearchModsResponse>, Error<()>> {
            let Self {
                client,
                author_id,
                category_id,
                category_ids,
                class_id,
                game_id,
                game_version,
                game_version_type_id,
                game_versions,
                index,
                mod_loader_type,
                mod_loader_types,
                page_size,
                primary_author_id,
                search_filter,
                slug,
                sort_field,
                sort_order,
            } = self;
            let author_id = author_id.map_err(Error::InvalidRequest)?;
            let category_id = category_id.map_err(Error::InvalidRequest)?;
            let category_ids = category_ids.map_err(Error::InvalidRequest)?;
            let class_id = class_id.map_err(Error::InvalidRequest)?;
            let game_id = game_id.map_err(Error::InvalidRequest)?;
            let game_version = game_version.map_err(Error::InvalidRequest)?;
            let game_version_type_id = game_version_type_id
                .map_err(Error::InvalidRequest)?;
            let game_versions = game_versions.map_err(Error::InvalidRequest)?;
            let index = index.map_err(Error::InvalidRequest)?;
            let mod_loader_type = mod_loader_type.map_err(Error::InvalidRequest)?;
            let mod_loader_types = mod_loader_types.map_err(Error::InvalidRequest)?;
            let page_size = page_size.map_err(Error::InvalidRequest)?;
            let primary_author_id = primary_author_id.map_err(Error::InvalidRequest)?;
            let search_filter = search_filter.map_err(Error::InvalidRequest)?;
            let slug = slug.map_err(Error::InvalidRequest)?;
            let sort_field = sort_field.map_err(Error::InvalidRequest)?;
            let sort_order = sort_order.map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/mods/search", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&QueryParam::new("authorId", &author_id))
                .query(&QueryParam::new("categoryId", &category_id))
                .query(&QueryParam::new("categoryIds", &category_ids))
                .query(&QueryParam::new("classId", &class_id))
                .query(&QueryParam::new("gameId", &game_id))
                .query(&QueryParam::new("gameVersion", &game_version))
                .query(&QueryParam::new("gameVersionTypeId", &game_version_type_id))
                .query(&QueryParam::new("gameVersions", &game_versions))
                .query(&QueryParam::new("index", &index))
                .query(&QueryParam::new("modLoaderType", &mod_loader_type))
                .query(&QueryParam::new("modLoaderTypes", &mod_loader_types))
                .query(&QueryParam::new("pageSize", &page_size))
                .query(&QueryParam::new("primaryAuthorId", &primary_author_id))
                .query(&QueryParam::new("searchFilter", &search_filter))
                .query(&QueryParam::new("slug", &slug))
                .query(&QueryParam::new("sortField", &sort_field))
                .query(&QueryParam::new("sortOrder", &sort_order))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "search_mods",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_mod`]

[`Client::get_mod`]: super::Client::get_mod*/
    #[derive(Debug, Clone)]
    pub struct GetMod<'a> {
        client: &'a super::Client,
        mod_id: Result<i32, String>,
    }
    impl<'a> GetMod<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                mod_id: Err("mod_id was not initialized".to_string()),
            }
        }
        pub fn mod_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.mod_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for mod_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/mods/{modId}`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetModResponse>, Error<()>> {
            let Self { client, mod_id } = self;
            let mod_id = mod_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/mods/{}", client.baseurl, encode_path(& mod_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_mod",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_mods`]

[`Client::get_mods`]: super::Client::get_mods*/
    #[derive(Debug, Clone)]
    pub struct GetMods<'a> {
        client: &'a super::Client,
        body: Result<types::builder::GetModsByIdsListRequestBody, String>,
    }
    impl<'a> GetMods<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }
        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetModsByIdsListRequestBody>,
            <V as std::convert::TryInto<
                types::GetModsByIdsListRequestBody,
            >>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| {
                    format!(
                        "conversion to `GetModsByIdsListRequestBody` for body failed: {}",
                        s
                    )
                });
            self
        }
        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::GetModsByIdsListRequestBody,
            ) -> types::builder::GetModsByIdsListRequestBody,
        {
            self.body = self.body.map(f);
            self
        }
        ///Sends a `POST` request to `/v1/mods`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetModsResponse>, Error<()>> {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::GetModsByIdsListRequestBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/mods", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_mods",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_featured_mods`]

[`Client::get_featured_mods`]: super::Client::get_featured_mods*/
    #[derive(Debug, Clone)]
    pub struct GetFeaturedMods<'a> {
        client: &'a super::Client,
        body: Result<types::builder::GetFeaturedModsRequestBody, String>,
    }
    impl<'a> GetFeaturedMods<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }
        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetFeaturedModsRequestBody>,
            <V as std::convert::TryInto<
                types::GetFeaturedModsRequestBody,
            >>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| {
                    format!(
                        "conversion to `GetFeaturedModsRequestBody` for body failed: {}",
                        s
                    )
                });
            self
        }
        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::GetFeaturedModsRequestBody,
            ) -> types::builder::GetFeaturedModsRequestBody,
        {
            self.body = self.body.map(f);
            self
        }
        ///Sends a `POST` request to `/v1/mods/featured`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetFeaturedModsResponse>, Error<()>> {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::GetFeaturedModsRequestBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/mods/featured", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_featured_mods",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_mod_description`]

[`Client::get_mod_description`]: super::Client::get_mod_description*/
    #[derive(Debug, Clone)]
    pub struct GetModDescription<'a> {
        client: &'a super::Client,
        mod_id: Result<i32, String>,
    }
    impl<'a> GetModDescription<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                mod_id: Err("mod_id was not initialized".to_string()),
            }
        }
        pub fn mod_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.mod_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for mod_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/mods/{modId}/description`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetModDescriptionResponse>, Error<()>> {
            let Self { client, mod_id } = self;
            let mod_id = mod_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/mods/{}/description", client.baseurl, encode_path(& mod_id
                .to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_mod_description",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_mod_file`]

[`Client::get_mod_file`]: super::Client::get_mod_file*/
    #[derive(Debug, Clone)]
    pub struct GetModFile<'a> {
        client: &'a super::Client,
        mod_id: Result<i32, String>,
        file_id: Result<i32, String>,
    }
    impl<'a> GetModFile<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                mod_id: Err("mod_id was not initialized".to_string()),
                file_id: Err("file_id was not initialized".to_string()),
            }
        }
        pub fn mod_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.mod_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for mod_id failed".to_string());
            self
        }
        pub fn file_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.file_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for file_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/mods/{modId}/files/{fileId}`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetModFileResponse>, Error<()>> {
            let Self { client, mod_id, file_id } = self;
            let mod_id = mod_id.map_err(Error::InvalidRequest)?;
            let file_id = file_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/mods/{}/files/{}", client.baseurl, encode_path(& mod_id
                .to_string()), encode_path(& file_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_mod_file",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_mod_files`]

[`Client::get_mod_files`]: super::Client::get_mod_files*/
    #[derive(Debug, Clone)]
    pub struct GetModFiles<'a> {
        client: &'a super::Client,
        mod_id: Result<i32, String>,
        game_version: Result<Option<::std::string::String>, String>,
        game_version_type_id: Result<Option<i32>, String>,
        index: Result<Option<i32>, String>,
        mod_loader_type: Result<Option<types::ModLoaderType>, String>,
        page_size: Result<Option<i32>, String>,
    }
    impl<'a> GetModFiles<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                mod_id: Err("mod_id was not initialized".to_string()),
                game_version: Ok(None),
                game_version_type_id: Ok(None),
                index: Ok(None),
                mod_loader_type: Ok(None),
                page_size: Ok(None),
            }
        }
        pub fn mod_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.mod_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for mod_id failed".to_string());
            self
        }
        pub fn game_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.game_version = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for game_version failed"
                        .to_string()
                });
            self
        }
        pub fn game_version_type_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.game_version_type_id = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `i32` for game_version_type_id failed".to_string()
                });
            self
        }
        pub fn index<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.index = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for index failed".to_string());
            self
        }
        pub fn mod_loader_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ModLoaderType>,
        {
            self.mod_loader_type = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `ModLoaderType` for mod_loader_type failed"
                        .to_string()
                });
            self
        }
        pub fn page_size<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.page_size = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for page_size failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/mods/{modId}/files`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetModFilesResponse>, Error<()>> {
            let Self {
                client,
                mod_id,
                game_version,
                game_version_type_id,
                index,
                mod_loader_type,
                page_size,
            } = self;
            let mod_id = mod_id.map_err(Error::InvalidRequest)?;
            let game_version = game_version.map_err(Error::InvalidRequest)?;
            let game_version_type_id = game_version_type_id
                .map_err(Error::InvalidRequest)?;
            let index = index.map_err(Error::InvalidRequest)?;
            let mod_loader_type = mod_loader_type.map_err(Error::InvalidRequest)?;
            let page_size = page_size.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/mods/{}/files", client.baseurl, encode_path(& mod_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&QueryParam::new("gameVersion", &game_version))
                .query(&QueryParam::new("gameVersionTypeId", &game_version_type_id))
                .query(&QueryParam::new("index", &index))
                .query(&QueryParam::new("modLoaderType", &mod_loader_type))
                .query(&QueryParam::new("pageSize", &page_size))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_mod_files",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_mod_file_changelog`]

[`Client::get_mod_file_changelog`]: super::Client::get_mod_file_changelog*/
    #[derive(Debug, Clone)]
    pub struct GetModFileChangelog<'a> {
        client: &'a super::Client,
        mod_id: Result<i32, String>,
        file_id: Result<i32, String>,
    }
    impl<'a> GetModFileChangelog<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                mod_id: Err("mod_id was not initialized".to_string()),
                file_id: Err("file_id was not initialized".to_string()),
            }
        }
        pub fn mod_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.mod_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for mod_id failed".to_string());
            self
        }
        pub fn file_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.file_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for file_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/mods/{modId}/files/{fileId}/changelog`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetModFileChangelogResponse>, Error<()>> {
            let Self { client, mod_id, file_id } = self;
            let mod_id = mod_id.map_err(Error::InvalidRequest)?;
            let file_id = file_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/mods/{}/files/{}/changelog", client.baseurl, encode_path(& mod_id
                .to_string()), encode_path(& file_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_mod_file_changelog",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_mod_file_download_url`]

[`Client::get_mod_file_download_url`]: super::Client::get_mod_file_download_url*/
    #[derive(Debug, Clone)]
    pub struct GetModFileDownloadUrl<'a> {
        client: &'a super::Client,
        mod_id: Result<i32, String>,
        file_id: Result<i32, String>,
    }
    impl<'a> GetModFileDownloadUrl<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                mod_id: Err("mod_id was not initialized".to_string()),
                file_id: Err("file_id was not initialized".to_string()),
            }
        }
        pub fn mod_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.mod_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for mod_id failed".to_string());
            self
        }
        pub fn file_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.file_id = value
                .try_into()
                .map_err(|_| "conversion to `i32` for file_id failed".to_string());
            self
        }
        ///Sends a `GET` request to `/v1/mods/{modId}/files/{fileId}/download-url`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetModFileDownloadUrlResponse>, Error<()>> {
            let Self { client, mod_id, file_id } = self;
            let mod_id = mod_id.map_err(Error::InvalidRequest)?;
            let file_id = file_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/mods/{}/files/{}/download-url", client.baseurl, encode_path(&
                mod_id.to_string()), encode_path(& file_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_mod_file_download_url",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_files`]

[`Client::get_files`]: super::Client::get_files*/
    #[derive(Debug, Clone)]
    pub struct GetFiles<'a> {
        client: &'a super::Client,
        body: Result<types::builder::GetModFilesRequestBody, String>,
    }
    impl<'a> GetFiles<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }
        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetModFilesRequestBody>,
            <V as std::convert::TryInto<
                types::GetModFilesRequestBody,
            >>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| {
                    format!(
                        "conversion to `GetModFilesRequestBody` for body failed: {}", s
                    )
                });
            self
        }
        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::GetModFilesRequestBody,
            ) -> types::builder::GetModFilesRequestBody,
        {
            self.body = self.body.map(f);
            self
        }
        ///Sends a `POST` request to `/v1/files`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetModFilesResponse>, Error<()>> {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::GetModFilesRequestBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/files", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_files",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_fingerprint_matches`]

[`Client::get_fingerprint_matches`]: super::Client::get_fingerprint_matches*/
    #[derive(Debug, Clone)]
    pub struct GetFingerprintMatches<'a> {
        client: &'a super::Client,
        body: Result<types::builder::GetFingerprintMatchesRequestBody, String>,
    }
    impl<'a> GetFingerprintMatches<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }
        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetFingerprintMatchesRequestBody>,
            <V as std::convert::TryInto<
                types::GetFingerprintMatchesRequestBody,
            >>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| {
                    format!(
                        "conversion to `GetFingerprintMatchesRequestBody` for body failed: {}",
                        s
                    )
                });
            self
        }
        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::GetFingerprintMatchesRequestBody,
            ) -> types::builder::GetFingerprintMatchesRequestBody,
        {
            self.body = self.body.map(f);
            self
        }
        ///Sends a `POST` request to `/v1/fingerprints`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetFingerprintMatchesResponse>, Error<()>> {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::GetFingerprintMatchesRequestBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/fingerprints", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_fingerprint_matches",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_fingerprint_fuzzy_matches`]

[`Client::get_fingerprint_fuzzy_matches`]: super::Client::get_fingerprint_fuzzy_matches*/
    #[derive(Debug, Clone)]
    pub struct GetFingerprintFuzzyMatches<'a> {
        client: &'a super::Client,
        body: Result<types::builder::GetFuzzyMatchesRequestBody, String>,
    }
    impl<'a> GetFingerprintFuzzyMatches<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }
        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetFuzzyMatchesRequestBody>,
            <V as std::convert::TryInto<
                types::GetFuzzyMatchesRequestBody,
            >>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| {
                    format!(
                        "conversion to `GetFuzzyMatchesRequestBody` for body failed: {}",
                        s
                    )
                });
            self
        }
        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::GetFuzzyMatchesRequestBody,
            ) -> types::builder::GetFuzzyMatchesRequestBody,
        {
            self.body = self.body.map(f);
            self
        }
        ///Sends a `POST` request to `/v1/fingerprints/fuzzy`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<types::GetFingerprintFuzzyMatchesResponse>,
            Error<()>,
        > {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::GetFuzzyMatchesRequestBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/fingerprints/fuzzy", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_fingerprint_fuzzy_matches",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_minecraft_versions`]

[`Client::get_minecraft_versions`]: super::Client::get_minecraft_versions*/
    #[derive(Debug, Clone)]
    pub struct GetMinecraftVersions<'a> {
        client: &'a super::Client,
    }
    impl<'a> GetMinecraftVersions<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/v1/minecraft/version`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetMinecraftVersionsResponse>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/v1/minecraft/version", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_minecraft_versions",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_specific_minecraft_version`]

[`Client::get_specific_minecraft_version`]: super::Client::get_specific_minecraft_version*/
    #[derive(Debug, Clone)]
    pub struct GetSpecificMinecraftVersion<'a> {
        client: &'a super::Client,
        game_version_string: Result<::std::string::String, String>,
    }
    impl<'a> GetSpecificMinecraftVersion<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                game_version_string: Err(
                    "game_version_string was not initialized".to_string(),
                ),
            }
        }
        pub fn game_version_string<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.game_version_string = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for game_version_string failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/v1/minecraft/version/{gameVersionString}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<types::GetSpecificMinecraftVersionResponse>,
            Error<()>,
        > {
            let Self { client, game_version_string } = self;
            let game_version_string = game_version_string
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/minecraft/version/{}", client.baseurl, encode_path(&
                game_version_string.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_specific_minecraft_version",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_minecraft_mod_loaders`]

[`Client::get_minecraft_mod_loaders`]: super::Client::get_minecraft_mod_loaders*/
    #[derive(Debug, Clone)]
    pub struct GetMinecraftModLoaders<'a> {
        client: &'a super::Client,
        include_all: Result<Option<bool>, String>,
        version: Result<Option<::std::string::String>, String>,
    }
    impl<'a> GetMinecraftModLoaders<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                include_all: Ok(None),
                version: Ok(None),
            }
        }
        pub fn include_all<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.include_all = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `bool` for include_all failed".to_string());
            self
        }
        pub fn version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.version = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for version failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/v1/minecraft/modloader`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::GetMinecraftModLoadersResponse>, Error<()>> {
            let Self { client, include_all, version } = self;
            let include_all = include_all.map_err(Error::InvalidRequest)?;
            let version = version.map_err(Error::InvalidRequest)?;
            let url = format!("{}/v1/minecraft/modloader", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&QueryParam::new("includeAll", &include_all))
                .query(&QueryParam::new("version", &version))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_minecraft_mod_loaders",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_specific_minecraft_mod_loader`]

[`Client::get_specific_minecraft_mod_loader`]: super::Client::get_specific_minecraft_mod_loader*/
    #[derive(Debug, Clone)]
    pub struct GetSpecificMinecraftModLoader<'a> {
        client: &'a super::Client,
        mod_loader_name: Result<::std::string::String, String>,
    }
    impl<'a> GetSpecificMinecraftModLoader<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                mod_loader_name: Err("mod_loader_name was not initialized".to_string()),
            }
        }
        pub fn mod_loader_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.mod_loader_name = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for mod_loader_name failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/v1/minecraft/modloader/{modLoaderName}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<types::GetSpecificMinecraftModLoaderResponse>,
            Error<()>,
        > {
            let Self { client, mod_loader_name } = self;
            let mod_loader_name = mod_loader_name.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/v1/minecraft/modloader/{}", client.baseurl, encode_path(&
                mod_loader_name.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map
                .append(
                    ::reqwest::header::HeaderName::from_static("api-version"),
                    ::reqwest::header::HeaderValue::from_static(
                        super::Client::api_version(),
                    ),
                );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_specific_minecraft_mod_loader",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
}
