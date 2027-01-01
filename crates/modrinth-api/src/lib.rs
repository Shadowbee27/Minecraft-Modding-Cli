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
    ///`AuthError`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct AuthError {
        ///The contents of the error
        pub description: ::std::string::String,
        ///The name of the error
        pub error: ::std::string::String,
    }
    impl AuthError {
        pub fn builder() -> builder::AuthError {
            Default::default()
        }
    }
    ///`BaseVersion`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct BaseVersion {
        ///The changelog for this version
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub changelog: ::std::option::Option<::std::string::String>,
        ///A list of specific versions of projects that this version depends on
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub dependencies: ::std::vec::Vec<VersionDependency>,
        ///Whether the version is featured or not
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub featured: ::std::option::Option<bool>,
        ///A list of versions of Minecraft that this version supports
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub game_versions: ::std::vec::Vec<::std::string::String>,
        ///The mod loaders that this version supports. In case of resource packs, use "minecraft"
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub loaders: ::std::vec::Vec<::std::string::String>,
        ///The name of this version
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<BaseVersionRequestedStatus>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<BaseVersionStatus>,
        ///The version number. Ideally will follow semantic versioning
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub version_number: ::std::option::Option<::std::string::String>,
        ///The release channel for this version
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub version_type: ::std::option::Option<BaseVersionVersionType>,
    }
    impl BaseVersion {
        pub fn builder() -> builder::BaseVersion {
            Default::default()
        }
    }
    ///`BaseVersionRequestedStatus`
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
    pub enum BaseVersionRequestedStatus {
        #[serde(rename = "listed")]
        Listed,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
    }
    impl ::std::fmt::Display for BaseVersionRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Listed => f.write_str("listed"),
                Self::Archived => f.write_str("archived"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
            }
        }
    }
    impl ::std::str::FromStr for BaseVersionRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "listed" => Ok(Self::Listed),
                "archived" => Ok(Self::Archived),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for BaseVersionRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for BaseVersionRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`BaseVersionStatus`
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
    pub enum BaseVersionStatus {
        #[serde(rename = "listed")]
        Listed,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for BaseVersionStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Listed => f.write_str("listed"),
                Self::Archived => f.write_str("archived"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for BaseVersionStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "listed" => Ok(Self::Listed),
                "archived" => Ok(Self::Archived),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "scheduled" => Ok(Self::Scheduled),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for BaseVersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for BaseVersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The release channel for this version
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
    pub enum BaseVersionVersionType {
        #[serde(rename = "release")]
        Release,
        #[serde(rename = "beta")]
        Beta,
        #[serde(rename = "alpha")]
        Alpha,
    }
    impl ::std::fmt::Display for BaseVersionVersionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Release => f.write_str("release"),
                Self::Beta => f.write_str("beta"),
                Self::Alpha => f.write_str("alpha"),
            }
        }
    }
    impl ::std::str::FromStr for BaseVersionVersionType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "release" => Ok(Self::Release),
                "beta" => Ok(Self::Beta),
                "alpha" => Ok(Self::Alpha),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for BaseVersionVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for BaseVersionVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`CategoryTag`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct CategoryTag {
        ///The header under which the category should go
        pub header: ::std::string::String,
        ///The SVG icon of a category
        pub icon: ::std::string::String,
        ///The name of the category
        pub name: ::std::string::String,
        ///The project type this category is applicable to
        pub project_type: ::std::string::String,
    }
    impl CategoryTag {
        pub fn builder() -> builder::CategoryTag {
            Default::default()
        }
    }
    ///`CreatableProject`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct CreatableProject {
        ///A list of additional categories that the project also has. These are supplementary to the featured categories, and does not include them again.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub additional_categories: ::std::vec::Vec<::std::string::String>,
        ///A long form description of the project
        pub body: ::std::string::String,
        ///A list of the featured categories that the project has.
        pub categories: ::std::vec::Vec<::std::string::String>,
        ///Deprecated - use `environment` instead.
        pub client_side: CreatableProjectClientSide,
        ///A short sentence summarizing the project, no more than a sentence or two.
        pub description: ::std::string::String,
        ///An optional invite link to the project's discord.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub discord_url: ::std::option::Option<::std::string::String>,
        ///A list of donation links for the project
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub donation_urls: ::std::vec::Vec<ProjectDonationUrl>,
        ///Gallery images to be uploaded with the created project. Deprecated - please upload gallery images after initial upload.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub gallery_items: ::std::vec::Vec<CreatableProjectGalleryItem>,
        ///A list of initial versions to upload with the created project. Deprecated - please upload version files after initial upload.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub initial_versions: ::std::vec::Vec<EditableVersion>,
        ///Whether the project should be saved as a draft instead of being sent to moderation for review. Deprecated - please always mark this as true.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub is_draft: ::std::option::Option<bool>,
        ///An optional link to where to submit bugs or issues with the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub issues_url: ::std::option::Option<::std::string::String>,
        ///The SPDX license ID of a project
        pub license_id: ::std::string::String,
        ///The URL to this license
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub license_url: ::std::option::Option<::std::string::String>,
        ///The project type of the project
        pub project_type: CreatableProjectProjectType,
        ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<CreatableProjectRequestedStatus>,
        ///Deprecated - use `environment` instead.
        pub server_side: CreatableProjectServerSide,
        ///The slug of a project, used for vanity URLs. Regex: ```^[\w!@$()`.+,"\-']{3,64}$```
        pub slug: ::std::string::String,
        ///An optional link to the source code of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub source_url: ::std::option::Option<::std::string::String>,
        ///The status of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<CreatableProjectStatus>,
        ///The title or name of the project
        pub title: ::std::string::String,
        ///An optional link to the project's wiki page or other relevant information
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub wiki_url: ::std::option::Option<::std::string::String>,
    }
    impl CreatableProject {
        pub fn builder() -> builder::CreatableProject {
            Default::default()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum CreatableProjectClientSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
    }
    impl ::std::fmt::Display for CreatableProjectClientSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableProjectClientSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CreatableProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`CreatableProjectGalleryItem`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CreatableProjectGalleryItem(
        pub ::std::option::Option<CreatableProjectGalleryItemInner>,
    );
    impl ::std::ops::Deref for CreatableProjectGalleryItem {
        type Target = ::std::option::Option<CreatableProjectGalleryItemInner>;
        fn deref(&self) -> &::std::option::Option<CreatableProjectGalleryItemInner> {
            &self.0
        }
    }
    impl ::std::convert::From<CreatableProjectGalleryItem>
    for ::std::option::Option<CreatableProjectGalleryItemInner> {
        fn from(value: CreatableProjectGalleryItem) -> Self {
            value.0
        }
    }
    impl ::std::convert::From<::std::option::Option<CreatableProjectGalleryItemInner>>
    for CreatableProjectGalleryItem {
        fn from(value: ::std::option::Option<CreatableProjectGalleryItemInner>) -> Self {
            Self(value)
        }
    }
    ///`CreatableProjectGalleryItemInner`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct CreatableProjectGalleryItemInner {
        ///The description of the gallery image
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Whether the image is featured in the gallery
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub featured: ::std::option::Option<bool>,
        ///The name of the multipart item where the gallery media is located
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub item: ::std::option::Option<::std::string::String>,
        ///The order of the gallery image. Gallery images are sorted by this field and then alphabetically by title.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub ordering: ::std::option::Option<i64>,
        ///The title of the gallery image
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<::std::string::String>,
    }
    impl CreatableProjectGalleryItemInner {
        pub fn builder() -> builder::CreatableProjectGalleryItemInner {
            Default::default()
        }
    }
    ///The project type of the project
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
    pub enum CreatableProjectProjectType {
        #[serde(rename = "mod")]
        Mod,
        #[serde(rename = "modpack")]
        Modpack,
    }
    impl ::std::fmt::Display for CreatableProjectProjectType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Mod => f.write_str("mod"),
                Self::Modpack => f.write_str("modpack"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableProjectProjectType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "mod" => Ok(Self::Mod),
                "modpack" => Ok(Self::Modpack),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableProjectProjectType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CreatableProjectProjectType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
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
    pub enum CreatableProjectRequestedStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "draft")]
        Draft,
    }
    impl ::std::fmt::Display for CreatableProjectRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Private => f.write_str("private"),
                Self::Draft => f.write_str("draft"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableProjectRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "unlisted" => Ok(Self::Unlisted),
                "private" => Ok(Self::Private),
                "draft" => Ok(Self::Draft),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for CreatableProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum CreatableProjectServerSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
    }
    impl ::std::fmt::Display for CreatableProjectServerSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableProjectServerSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CreatableProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The status of the project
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
    pub enum CreatableProjectStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "rejected")]
        Rejected,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "processing")]
        Processing,
        #[serde(rename = "withheld")]
        Withheld,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for CreatableProjectStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Rejected => f.write_str("rejected"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Processing => f.write_str("processing"),
                Self::Withheld => f.write_str("withheld"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Private => f.write_str("private"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableProjectStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "rejected" => Ok(Self::Rejected),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "processing" => Ok(Self::Processing),
                "withheld" => Ok(Self::Withheld),
                "scheduled" => Ok(Self::Scheduled),
                "private" => Ok(Self::Private),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CreatableProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`CreatableReport`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct CreatableReport {
        ///The extended explanation of the report
        pub body: ::std::string::String,
        ///The ID of the item (project, version, or user) being reported
        pub item_id: ::std::string::String,
        ///The type of the item being reported
        pub item_type: CreatableReportItemType,
        ///The type of the report being sent
        pub report_type: ::std::string::String,
    }
    impl CreatableReport {
        pub fn builder() -> builder::CreatableReport {
            Default::default()
        }
    }
    ///The type of the item being reported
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
    pub enum CreatableReportItemType {
        #[serde(rename = "project")]
        Project,
        #[serde(rename = "user")]
        User,
        #[serde(rename = "version")]
        Version,
    }
    impl ::std::fmt::Display for CreatableReportItemType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Project => f.write_str("project"),
                Self::User => f.write_str("user"),
                Self::Version => f.write_str("version"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableReportItemType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "project" => Ok(Self::Project),
                "user" => Ok(Self::User),
                "version" => Ok(Self::Version),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableReportItemType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CreatableReportItemType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`CreatableVersion`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct CreatableVersion {
        ///The changelog for this version
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub changelog: ::std::option::Option<::std::string::String>,
        ///A list of specific versions of projects that this version depends on
        pub dependencies: ::std::vec::Vec<VersionDependency>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub environment: ::std::option::Option<EnvironmentInputEnum>,
        ///Whether the version is featured or not
        pub featured: bool,
        ///An array of the multipart field names of each file that goes with this version
        pub file_parts: ::std::vec::Vec<::std::string::String>,
        ///A map of file parts to their associated file type, a file type is used for additional files such as sources jars.
        #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
        pub file_types: ::std::collections::HashMap<::std::string::String, FileTypeEnum>,
        ///A list of versions of Minecraft that this version supports
        pub game_versions: ::std::vec::Vec<::std::string::String>,
        ///The mod loaders that this version supports. In case of resource packs, use "minecraft"
        pub loaders: ::std::vec::Vec<::std::string::String>,
        ///The name of this version
        pub name: ::std::string::String,
        ///The multipart field name of the primary file
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub primary_file: ::std::option::Option<::std::string::String>,
        ///The ID of the project this version is for
        pub project_id: ::std::string::String,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<CreatableVersionRequestedStatus>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<CreatableVersionStatus>,
        ///The version number. Ideally will follow semantic versioning
        pub version_number: ::std::string::String,
        ///The release channel for this version
        pub version_type: CreatableVersionVersionType,
    }
    impl CreatableVersion {
        pub fn builder() -> builder::CreatableVersion {
            Default::default()
        }
    }
    ///`CreatableVersionRequestedStatus`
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
    pub enum CreatableVersionRequestedStatus {
        #[serde(rename = "listed")]
        Listed,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
    }
    impl ::std::fmt::Display for CreatableVersionRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Listed => f.write_str("listed"),
                Self::Archived => f.write_str("archived"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableVersionRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "listed" => Ok(Self::Listed),
                "archived" => Ok(Self::Archived),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableVersionRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for CreatableVersionRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`CreatableVersionStatus`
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
    pub enum CreatableVersionStatus {
        #[serde(rename = "listed")]
        Listed,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for CreatableVersionStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Listed => f.write_str("listed"),
                Self::Archived => f.write_str("archived"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableVersionStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "listed" => Ok(Self::Listed),
                "archived" => Ok(Self::Archived),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "scheduled" => Ok(Self::Scheduled),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableVersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CreatableVersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The release channel for this version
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
    pub enum CreatableVersionVersionType {
        #[serde(rename = "release")]
        Release,
        #[serde(rename = "beta")]
        Beta,
        #[serde(rename = "alpha")]
        Alpha,
    }
    impl ::std::fmt::Display for CreatableVersionVersionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Release => f.write_str("release"),
                Self::Beta => f.write_str("beta"),
                Self::Alpha => f.write_str("alpha"),
            }
        }
    }
    impl ::std::str::FromStr for CreatableVersionVersionType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "release" => Ok(Self::Release),
                "beta" => Ok(Self::Beta),
                "alpha" => Ok(Self::Alpha),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreatableVersionVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CreatableVersionVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`CreateProjectBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct CreateProjectBody {
        pub data: CreatableProject,
        ///Project icon file
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub icon: ::std::option::Option<CreateProjectBodyIcon>,
    }
    impl CreateProjectBody {
        pub fn builder() -> builder::CreateProjectBody {
            Default::default()
        }
    }
    ///Project icon file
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
    pub enum CreateProjectBodyIcon {
        #[serde(rename = "*.png")]
        Png,
        #[serde(rename = "*.jpg")]
        Jpg,
        #[serde(rename = "*.jpeg")]
        Jpeg,
        #[serde(rename = "*.bmp")]
        Bmp,
        #[serde(rename = "*.gif")]
        Gif,
        #[serde(rename = "*.webp")]
        Webp,
        #[serde(rename = "*.svg")]
        Svg,
        #[serde(rename = "*.svgz")]
        Svgz,
        #[serde(rename = "*.rgb")]
        Rgb,
    }
    impl ::std::fmt::Display for CreateProjectBodyIcon {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Png => f.write_str("*.png"),
                Self::Jpg => f.write_str("*.jpg"),
                Self::Jpeg => f.write_str("*.jpeg"),
                Self::Bmp => f.write_str("*.bmp"),
                Self::Gif => f.write_str("*.gif"),
                Self::Webp => f.write_str("*.webp"),
                Self::Svg => f.write_str("*.svg"),
                Self::Svgz => f.write_str("*.svgz"),
                Self::Rgb => f.write_str("*.rgb"),
            }
        }
    }
    impl ::std::str::FromStr for CreateProjectBodyIcon {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "*.png" => Ok(Self::Png),
                "*.jpg" => Ok(Self::Jpg),
                "*.jpeg" => Ok(Self::Jpeg),
                "*.bmp" => Ok(Self::Bmp),
                "*.gif" => Ok(Self::Gif),
                "*.webp" => Ok(Self::Webp),
                "*.svg" => Ok(Self::Svg),
                "*.svgz" => Ok(Self::Svgz),
                "*.rgb" => Ok(Self::Rgb),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CreateProjectBodyIcon {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CreateProjectBodyIcon {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`CreateVersionBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct CreateVersionBody {
        pub data: CreatableVersion,
    }
    impl CreateVersionBody {
        pub fn builder() -> builder::CreateVersionBody {
            Default::default()
        }
    }
    ///`DisclosureTypeEnum`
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
    pub enum DisclosureTypeEnum {
        #[serde(rename = "ai_content")]
        AiContent,
        #[serde(rename = "ai_content_code")]
        AiContentCode,
        #[serde(rename = "ai_content_assets")]
        AiContentAssets,
        #[serde(rename = "ai_content_text")]
        AiContentText,
        #[serde(rename = "ai_functionality")]
        AiFunctionality,
        #[serde(rename = "advertisements")]
        Advertisements,
        #[serde(rename = "epilepsy_triggers")]
        EpilepsyTriggers,
        #[serde(rename = "system_interactions")]
        SystemInteractions,
        #[serde(rename = "telemetry")]
        Telemetry,
        #[serde(rename = "telemetry_opt_in")]
        TelemetryOptIn,
        #[serde(rename = "telemetry_opt_out")]
        TelemetryOptOut,
        #[serde(rename = "telemetry_always_active")]
        TelemetryAlwaysActive,
        #[serde(rename = "derivative_work")]
        DerivativeWork,
        #[serde(rename = "paid_features")]
        PaidFeatures,
        #[serde(rename = "archived")]
        Archived,
    }
    impl ::std::fmt::Display for DisclosureTypeEnum {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AiContent => f.write_str("ai_content"),
                Self::AiContentCode => f.write_str("ai_content_code"),
                Self::AiContentAssets => f.write_str("ai_content_assets"),
                Self::AiContentText => f.write_str("ai_content_text"),
                Self::AiFunctionality => f.write_str("ai_functionality"),
                Self::Advertisements => f.write_str("advertisements"),
                Self::EpilepsyTriggers => f.write_str("epilepsy_triggers"),
                Self::SystemInteractions => f.write_str("system_interactions"),
                Self::Telemetry => f.write_str("telemetry"),
                Self::TelemetryOptIn => f.write_str("telemetry_opt_in"),
                Self::TelemetryOptOut => f.write_str("telemetry_opt_out"),
                Self::TelemetryAlwaysActive => f.write_str("telemetry_always_active"),
                Self::DerivativeWork => f.write_str("derivative_work"),
                Self::PaidFeatures => f.write_str("paid_features"),
                Self::Archived => f.write_str("archived"),
            }
        }
    }
    impl ::std::str::FromStr for DisclosureTypeEnum {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "ai_content" => Ok(Self::AiContent),
                "ai_content_code" => Ok(Self::AiContentCode),
                "ai_content_assets" => Ok(Self::AiContentAssets),
                "ai_content_text" => Ok(Self::AiContentText),
                "ai_functionality" => Ok(Self::AiFunctionality),
                "advertisements" => Ok(Self::Advertisements),
                "epilepsy_triggers" => Ok(Self::EpilepsyTriggers),
                "system_interactions" => Ok(Self::SystemInteractions),
                "telemetry" => Ok(Self::Telemetry),
                "telemetry_opt_in" => Ok(Self::TelemetryOptIn),
                "telemetry_opt_out" => Ok(Self::TelemetryOptOut),
                "telemetry_always_active" => Ok(Self::TelemetryAlwaysActive),
                "derivative_work" => Ok(Self::DerivativeWork),
                "paid_features" => Ok(Self::PaidFeatures),
                "archived" => Ok(Self::Archived),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for DisclosureTypeEnum {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for DisclosureTypeEnum {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`DonationPlatformTag`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct DonationPlatformTag {
        ///The full name of the donation platform
        pub name: ::std::string::String,
        ///The short identifier of the donation platform
        pub short: ::std::string::String,
    }
    impl DonationPlatformTag {
        pub fn builder() -> builder::DonationPlatformTag {
            Default::default()
        }
    }
    ///`EditableFileType`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct EditableFileType {
        ///The hash algorithm of the hash specified in the hash field
        pub algorithm: ::std::string::String,
        pub file_type: FileTypeEnum,
        ///The hash of the file you're editing
        pub hash: ::std::string::String,
    }
    impl EditableFileType {
        pub fn builder() -> builder::EditableFileType {
            Default::default()
        }
    }
    ///`EditableProject`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct EditableProject {
        ///A list of additional categories that the project also has. These are supplementary to the featured categories, and does not include them again.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub additional_categories: ::std::vec::Vec<::std::string::String>,
        ///A long form description of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub body: ::std::option::Option<::std::string::String>,
        ///A list of the featured categories that the project has.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub categories: ::std::vec::Vec<::std::string::String>,
        ///Deprecated - use `environment` instead.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub client_side: ::std::option::Option<EditableProjectClientSide>,
        ///A short sentence summarizing the project, no more than a sentence or two.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///An optional invite link to the project's discord.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub discord_url: ::std::option::Option<::std::string::String>,
        ///A list of donation links for the project
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub donation_urls: ::std::vec::Vec<ProjectDonationUrl>,
        ///An optional link to where to submit bugs or issues with the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub issues_url: ::std::option::Option<::std::string::String>,
        ///The SPDX license ID of a project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub license_id: ::std::option::Option<::std::string::String>,
        ///The URL to this license
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub license_url: ::std::option::Option<::std::string::String>,
        ///The title of the moderators' message for the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub moderation_message: ::std::option::Option<::std::string::String>,
        ///The body of the moderators' message for the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub moderation_message_body: ::std::option::Option<::std::string::String>,
        ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<EditableProjectRequestedStatus>,
        ///Deprecated - use `environment` instead.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub server_side: ::std::option::Option<EditableProjectServerSide>,
        ///The slug of a project, used for vanity URLs. Regex: ```^[\w!@$()`.+,"\-']{3,64}$```
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        ///An optional link to the source code of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub source_url: ::std::option::Option<::std::string::String>,
        ///The status of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<EditableProjectStatus>,
        ///The title or name of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<::std::string::String>,
        ///An optional link to the project's wiki page or other relevant information
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub wiki_url: ::std::option::Option<::std::string::String>,
    }
    impl EditableProject {
        pub fn builder() -> builder::EditableProject {
            Default::default()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum EditableProjectClientSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
    }
    impl ::std::fmt::Display for EditableProjectClientSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
            }
        }
    }
    impl ::std::str::FromStr for EditableProjectClientSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EditableProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for EditableProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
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
    pub enum EditableProjectRequestedStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "draft")]
        Draft,
    }
    impl ::std::fmt::Display for EditableProjectRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Private => f.write_str("private"),
                Self::Draft => f.write_str("draft"),
            }
        }
    }
    impl ::std::str::FromStr for EditableProjectRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "unlisted" => Ok(Self::Unlisted),
                "private" => Ok(Self::Private),
                "draft" => Ok(Self::Draft),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EditableProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for EditableProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum EditableProjectServerSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
    }
    impl ::std::fmt::Display for EditableProjectServerSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
            }
        }
    }
    impl ::std::str::FromStr for EditableProjectServerSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EditableProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for EditableProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The status of the project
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
    pub enum EditableProjectStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "rejected")]
        Rejected,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "processing")]
        Processing,
        #[serde(rename = "withheld")]
        Withheld,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for EditableProjectStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Rejected => f.write_str("rejected"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Processing => f.write_str("processing"),
                Self::Withheld => f.write_str("withheld"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Private => f.write_str("private"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for EditableProjectStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "rejected" => Ok(Self::Rejected),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "processing" => Ok(Self::Processing),
                "withheld" => Ok(Self::Withheld),
                "scheduled" => Ok(Self::Scheduled),
                "private" => Ok(Self::Private),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EditableProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for EditableProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`EditableUser`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct EditableUser {
        ///A description of the user
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub bio: ::std::option::Option<::std::string::String>,
        ///The user's email (only displayed if requesting your own account). Requires `USER_READ_EMAIL` PAT scope.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<::std::string::String>,
        ///The user's display name
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub payout_data: ::std::option::Option<UserPayoutData>,
        ///The user's username
        pub username: ::std::string::String,
    }
    impl EditableUser {
        pub fn builder() -> builder::EditableUser {
            Default::default()
        }
    }
    ///`EditableVersion`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct EditableVersion {
        ///The changelog for this version
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub changelog: ::std::option::Option<::std::string::String>,
        ///A list of specific versions of projects that this version depends on
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub dependencies: ::std::vec::Vec<VersionDependency>,
        ///Whether the version is featured or not
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub featured: ::std::option::Option<bool>,
        ///A list of file_types to edit
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub file_types: ::std::vec::Vec<EditableFileType>,
        ///A list of versions of Minecraft that this version supports
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub game_versions: ::std::vec::Vec<::std::string::String>,
        ///The mod loaders that this version supports. In case of resource packs, use "minecraft"
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub loaders: ::std::vec::Vec<::std::string::String>,
        ///The name of this version
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        ///The hash format and the hash of the new primary file
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub primary_file: ::std::vec::Vec<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<EditableVersionRequestedStatus>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<EditableVersionStatus>,
        ///The version number. Ideally will follow semantic versioning
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub version_number: ::std::option::Option<::std::string::String>,
        ///The release channel for this version
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub version_type: ::std::option::Option<EditableVersionVersionType>,
    }
    impl EditableVersion {
        pub fn builder() -> builder::EditableVersion {
            Default::default()
        }
    }
    ///`EditableVersionRequestedStatus`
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
    pub enum EditableVersionRequestedStatus {
        #[serde(rename = "listed")]
        Listed,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
    }
    impl ::std::fmt::Display for EditableVersionRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Listed => f.write_str("listed"),
                Self::Archived => f.write_str("archived"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
            }
        }
    }
    impl ::std::str::FromStr for EditableVersionRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "listed" => Ok(Self::Listed),
                "archived" => Ok(Self::Archived),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EditableVersionRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for EditableVersionRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`EditableVersionStatus`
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
    pub enum EditableVersionStatus {
        #[serde(rename = "listed")]
        Listed,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for EditableVersionStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Listed => f.write_str("listed"),
                Self::Archived => f.write_str("archived"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for EditableVersionStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "listed" => Ok(Self::Listed),
                "archived" => Ok(Self::Archived),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "scheduled" => Ok(Self::Scheduled),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EditableVersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for EditableVersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The release channel for this version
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
    pub enum EditableVersionVersionType {
        #[serde(rename = "release")]
        Release,
        #[serde(rename = "beta")]
        Beta,
        #[serde(rename = "alpha")]
        Alpha,
    }
    impl ::std::fmt::Display for EditableVersionVersionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Release => f.write_str("release"),
                Self::Beta => f.write_str("beta"),
                Self::Alpha => f.write_str("alpha"),
            }
        }
    }
    impl ::std::str::FromStr for EditableVersionVersionType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "release" => Ok(Self::Release),
                "beta" => Ok(Self::Beta),
                "alpha" => Ok(Self::Alpha),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EditableVersionVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for EditableVersionVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The environment a project or version supports. For an explanation of each environment, see the blog post here: https://modrinth.com/news/article/new-environments/#new-system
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
    pub enum EnvironmentEnum {
        #[serde(rename = "client_and_server")]
        ClientAndServer,
        #[serde(rename = "client_only")]
        ClientOnly,
        #[serde(rename = "client_only_server_optional")]
        ClientOnlyServerOptional,
        #[serde(rename = "singleplayer_only")]
        SingleplayerOnly,
        #[serde(rename = "server_only")]
        ServerOnly,
        #[serde(rename = "server_only_client_optional")]
        ServerOnlyClientOptional,
        #[serde(rename = "dedicated_server_only")]
        DedicatedServerOnly,
        #[serde(rename = "client_or_server")]
        ClientOrServer,
        #[serde(rename = "client_or_server_prefers_both")]
        ClientOrServerPrefersBoth,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for EnvironmentEnum {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ClientAndServer => f.write_str("client_and_server"),
                Self::ClientOnly => f.write_str("client_only"),
                Self::ClientOnlyServerOptional => {
                    f.write_str("client_only_server_optional")
                }
                Self::SingleplayerOnly => f.write_str("singleplayer_only"),
                Self::ServerOnly => f.write_str("server_only"),
                Self::ServerOnlyClientOptional => {
                    f.write_str("server_only_client_optional")
                }
                Self::DedicatedServerOnly => f.write_str("dedicated_server_only"),
                Self::ClientOrServer => f.write_str("client_or_server"),
                Self::ClientOrServerPrefersBoth => {
                    f.write_str("client_or_server_prefers_both")
                }
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for EnvironmentEnum {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "client_and_server" => Ok(Self::ClientAndServer),
                "client_only" => Ok(Self::ClientOnly),
                "client_only_server_optional" => Ok(Self::ClientOnlyServerOptional),
                "singleplayer_only" => Ok(Self::SingleplayerOnly),
                "server_only" => Ok(Self::ServerOnly),
                "server_only_client_optional" => Ok(Self::ServerOnlyClientOptional),
                "dedicated_server_only" => Ok(Self::DedicatedServerOnly),
                "client_or_server" => Ok(Self::ClientOrServer),
                "client_or_server_prefers_both" => Ok(Self::ClientOrServerPrefersBoth),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EnvironmentEnum {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for EnvironmentEnum {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The environment a version supports. For an explanation of each environment, see the blog post here: https://modrinth.com/news/article/new-environments/#new-system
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
    pub enum EnvironmentInputEnum {
        #[serde(rename = "client_and_server")]
        ClientAndServer,
        #[serde(rename = "client_only")]
        ClientOnly,
        #[serde(rename = "client_only_server_optional")]
        ClientOnlyServerOptional,
        #[serde(rename = "singleplayer_only")]
        SingleplayerOnly,
        #[serde(rename = "server_only")]
        ServerOnly,
        #[serde(rename = "server_only_client_optional")]
        ServerOnlyClientOptional,
        #[serde(rename = "dedicated_server_only")]
        DedicatedServerOnly,
        #[serde(rename = "client_or_server")]
        ClientOrServer,
        #[serde(rename = "client_or_server_prefers_both")]
        ClientOrServerPrefersBoth,
    }
    impl ::std::fmt::Display for EnvironmentInputEnum {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ClientAndServer => f.write_str("client_and_server"),
                Self::ClientOnly => f.write_str("client_only"),
                Self::ClientOnlyServerOptional => {
                    f.write_str("client_only_server_optional")
                }
                Self::SingleplayerOnly => f.write_str("singleplayer_only"),
                Self::ServerOnly => f.write_str("server_only"),
                Self::ServerOnlyClientOptional => {
                    f.write_str("server_only_client_optional")
                }
                Self::DedicatedServerOnly => f.write_str("dedicated_server_only"),
                Self::ClientOrServer => f.write_str("client_or_server"),
                Self::ClientOrServerPrefersBoth => {
                    f.write_str("client_or_server_prefers_both")
                }
            }
        }
    }
    impl ::std::str::FromStr for EnvironmentInputEnum {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "client_and_server" => Ok(Self::ClientAndServer),
                "client_only" => Ok(Self::ClientOnly),
                "client_only_server_optional" => Ok(Self::ClientOnlyServerOptional),
                "singleplayer_only" => Ok(Self::SingleplayerOnly),
                "server_only" => Ok(Self::ServerOnly),
                "server_only_client_optional" => Ok(Self::ServerOnlyClientOptional),
                "dedicated_server_only" => Ok(Self::DedicatedServerOnly),
                "client_or_server" => Ok(Self::ClientOrServer),
                "client_or_server_prefers_both" => Ok(Self::ClientOrServerPrefersBoth),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for EnvironmentInputEnum {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for EnvironmentInputEnum {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`FileTypeEnum`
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
    pub enum FileTypeEnum {
        #[serde(rename = "required-resource-pack")]
        RequiredResourcePack,
        #[serde(rename = "optional-resource-pack")]
        OptionalResourcePack,
        #[serde(rename = "sources-jar")]
        SourcesJar,
        #[serde(rename = "dev-jar")]
        DevJar,
        #[serde(rename = "javadoc-jar")]
        JavadocJar,
        #[serde(rename = "unknown")]
        Unknown,
        #[serde(rename = "signature")]
        Signature,
    }
    impl ::std::fmt::Display for FileTypeEnum {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::RequiredResourcePack => f.write_str("required-resource-pack"),
                Self::OptionalResourcePack => f.write_str("optional-resource-pack"),
                Self::SourcesJar => f.write_str("sources-jar"),
                Self::DevJar => f.write_str("dev-jar"),
                Self::JavadocJar => f.write_str("javadoc-jar"),
                Self::Unknown => f.write_str("unknown"),
                Self::Signature => f.write_str("signature"),
            }
        }
    }
    impl ::std::str::FromStr for FileTypeEnum {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required-resource-pack" => Ok(Self::RequiredResourcePack),
                "optional-resource-pack" => Ok(Self::OptionalResourcePack),
                "sources-jar" => Ok(Self::SourcesJar),
                "dev-jar" => Ok(Self::DevJar),
                "javadoc-jar" => Ok(Self::JavadocJar),
                "unknown" => Ok(Self::Unknown),
                "signature" => Ok(Self::Signature),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for FileTypeEnum {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for FileTypeEnum {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///A list of the recommended and latest versions for each Minecraft release
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ForgeUpdateCheckerPromos {
        ///The latest mod version for `{version}`. Shows versions with the `alpha` and `beta` version types.
        #[serde(
            rename = "{version}-latest",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub version_latest: ::std::option::Option<::std::string::String>,
        ///The mod version that is recommended for `{version}`. Excludes versions with the `alpha` and `beta` version types.
        #[serde(
            rename = "{version}-recommended",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub version_recommended: ::std::option::Option<::std::string::String>,
    }
    impl ForgeUpdateCheckerPromos {
        pub fn builder() -> builder::ForgeUpdateCheckerPromos {
            Default::default()
        }
    }
    ///Mod version information that can be consumed by Forge's update checker
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ForgeUpdates {
        ///A link to the mod page
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub homepage: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub promos: ::std::option::Option<ForgeUpdateCheckerPromos>,
    }
    impl ForgeUpdates {
        pub fn builder() -> builder::ForgeUpdates {
            Default::default()
        }
    }
    ///`ForgeUpdatesNeoforge`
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
    pub enum ForgeUpdatesNeoforge {
        #[serde(rename = "only")]
        Only,
        #[serde(rename = "include")]
        Include,
    }
    impl ::std::fmt::Display for ForgeUpdatesNeoforge {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Only => f.write_str("only"),
                Self::Include => f.write_str("include"),
            }
        }
    }
    impl ::std::str::FromStr for ForgeUpdatesNeoforge {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "only" => Ok(Self::Only),
                "include" => Ok(Self::Include),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ForgeUpdatesNeoforge {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ForgeUpdatesNeoforge {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`GalleryImage`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct GalleryImage(pub ::std::option::Option<GalleryImageInner>);
    impl ::std::ops::Deref for GalleryImage {
        type Target = ::std::option::Option<GalleryImageInner>;
        fn deref(&self) -> &::std::option::Option<GalleryImageInner> {
            &self.0
        }
    }
    impl ::std::convert::From<GalleryImage>
    for ::std::option::Option<GalleryImageInner> {
        fn from(value: GalleryImage) -> Self {
            value.0
        }
    }
    impl ::std::convert::From<::std::option::Option<GalleryImageInner>>
    for GalleryImage {
        fn from(value: ::std::option::Option<GalleryImageInner>) -> Self {
            Self(value)
        }
    }
    ///`GalleryImageInner`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GalleryImageInner {
        ///The date and time the gallery image was created
        pub created: ::std::string::String,
        ///The description of the gallery image
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Whether the image is featured in the gallery
        pub featured: bool,
        ///The order of the gallery image. Gallery images are sorted by this field and then alphabetically by title.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub ordering: ::std::option::Option<i64>,
        ///The title of the gallery image
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<::std::string::String>,
        ///The URL of the gallery image
        pub url: ::std::string::String,
    }
    impl GalleryImageInner {
        pub fn builder() -> builder::GalleryImageInner {
            Default::default()
        }
    }
    ///`GameVersionTag`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GameVersionTag {
        ///The date of the game version release
        pub date: ::std::string::String,
        ///Whether or not this is a major version, used for Featured Versions
        pub major: bool,
        ///The name/number of the game version
        pub version: ::std::string::String,
        ///The type of the game version
        pub version_type: GameVersionTagVersionType,
    }
    impl GameVersionTag {
        pub fn builder() -> builder::GameVersionTag {
            Default::default()
        }
    }
    ///The type of the game version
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
    pub enum GameVersionTagVersionType {
        #[serde(rename = "release")]
        Release,
        #[serde(rename = "snapshot")]
        Snapshot,
        #[serde(rename = "alpha")]
        Alpha,
        #[serde(rename = "beta")]
        Beta,
    }
    impl ::std::fmt::Display for GameVersionTagVersionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Release => f.write_str("release"),
                Self::Snapshot => f.write_str("snapshot"),
                Self::Alpha => f.write_str("alpha"),
                Self::Beta => f.write_str("beta"),
            }
        }
    }
    impl ::std::str::FromStr for GameVersionTagVersionType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "release" => Ok(Self::Release),
                "snapshot" => Ok(Self::Snapshot),
                "alpha" => Ok(Self::Alpha),
                "beta" => Ok(Self::Beta),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for GameVersionTagVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for GameVersionTagVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`GetLatestVersionFromHashAlgorithm`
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
    pub enum GetLatestVersionFromHashAlgorithm {
        #[serde(rename = "sha1")]
        Sha1,
        #[serde(rename = "sha512")]
        Sha512,
    }
    impl ::std::fmt::Display for GetLatestVersionFromHashAlgorithm {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Sha1 => f.write_str("sha1"),
                Self::Sha512 => f.write_str("sha512"),
            }
        }
    }
    impl ::std::str::FromStr for GetLatestVersionFromHashAlgorithm {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "sha1" => Ok(Self::Sha1),
                "sha512" => Ok(Self::Sha512),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for GetLatestVersionFromHashAlgorithm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for GetLatestVersionFromHashAlgorithm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::default::Default for GetLatestVersionFromHashAlgorithm {
        fn default() -> Self {
            GetLatestVersionFromHashAlgorithm::Sha1
        }
    }
    ///`GetLatestVersionFromHashBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GetLatestVersionFromHashBody {
        pub game_versions: ::std::vec::Vec<::std::string::String>,
        pub loaders: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub version_types: ::std::vec::Vec<GetLatestVersionFromHashBodyVersionTypesItem>,
    }
    impl GetLatestVersionFromHashBody {
        pub fn builder() -> builder::GetLatestVersionFromHashBody {
            Default::default()
        }
    }
    ///`GetLatestVersionFromHashBodyVersionTypesItem`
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
    pub enum GetLatestVersionFromHashBodyVersionTypesItem {
        #[serde(rename = "release")]
        Release,
        #[serde(rename = "alpha")]
        Alpha,
        #[serde(rename = "beta")]
        Beta,
    }
    impl ::std::fmt::Display for GetLatestVersionFromHashBodyVersionTypesItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Release => f.write_str("release"),
                Self::Alpha => f.write_str("alpha"),
                Self::Beta => f.write_str("beta"),
            }
        }
    }
    impl ::std::str::FromStr for GetLatestVersionFromHashBodyVersionTypesItem {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "release" => Ok(Self::Release),
                "alpha" => Ok(Self::Alpha),
                "beta" => Ok(Self::Beta),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for GetLatestVersionFromHashBodyVersionTypesItem {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for GetLatestVersionFromHashBodyVersionTypesItem {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`GetLatestVersionsFromHashesBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct GetLatestVersionsFromHashesBody {
        pub algorithm: GetLatestVersionsFromHashesBodyAlgorithm,
        pub game_versions: ::std::vec::Vec<::std::string::String>,
        pub hashes: ::std::vec::Vec<::std::string::String>,
        pub loaders: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub version_types: ::std::vec::Vec<
            GetLatestVersionsFromHashesBodyVersionTypesItem,
        >,
    }
    impl GetLatestVersionsFromHashesBody {
        pub fn builder() -> builder::GetLatestVersionsFromHashesBody {
            Default::default()
        }
    }
    ///`GetLatestVersionsFromHashesBodyAlgorithm`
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
    pub enum GetLatestVersionsFromHashesBodyAlgorithm {
        #[serde(rename = "sha1")]
        Sha1,
        #[serde(rename = "sha512")]
        Sha512,
    }
    impl ::std::fmt::Display for GetLatestVersionsFromHashesBodyAlgorithm {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Sha1 => f.write_str("sha1"),
                Self::Sha512 => f.write_str("sha512"),
            }
        }
    }
    impl ::std::str::FromStr for GetLatestVersionsFromHashesBodyAlgorithm {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "sha1" => Ok(Self::Sha1),
                "sha512" => Ok(Self::Sha512),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for GetLatestVersionsFromHashesBodyAlgorithm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for GetLatestVersionsFromHashesBodyAlgorithm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`GetLatestVersionsFromHashesBodyVersionTypesItem`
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
    pub enum GetLatestVersionsFromHashesBodyVersionTypesItem {
        #[serde(rename = "release")]
        Release,
        #[serde(rename = "alpha")]
        Alpha,
        #[serde(rename = "beta")]
        Beta,
    }
    impl ::std::fmt::Display for GetLatestVersionsFromHashesBodyVersionTypesItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Release => f.write_str("release"),
                Self::Alpha => f.write_str("alpha"),
                Self::Beta => f.write_str("beta"),
            }
        }
    }
    impl ::std::str::FromStr for GetLatestVersionsFromHashesBodyVersionTypesItem {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "release" => Ok(Self::Release),
                "alpha" => Ok(Self::Alpha),
                "beta" => Ok(Self::Beta),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str>
    for GetLatestVersionsFromHashesBodyVersionTypesItem {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for GetLatestVersionsFromHashesBodyVersionTypesItem {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///A list of hashes and the algorithm used to create them
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct HashList {
        pub algorithm: HashListAlgorithm,
        pub hashes: ::std::vec::Vec<::std::string::String>,
    }
    impl HashList {
        pub fn builder() -> builder::HashList {
            Default::default()
        }
    }
    ///`HashListAlgorithm`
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
    pub enum HashListAlgorithm {
        #[serde(rename = "sha1")]
        Sha1,
        #[serde(rename = "sha512")]
        Sha512,
    }
    impl ::std::fmt::Display for HashListAlgorithm {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Sha1 => f.write_str("sha1"),
                Self::Sha512 => f.write_str("sha512"),
            }
        }
    }
    impl ::std::str::FromStr for HashListAlgorithm {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "sha1" => Ok(Self::Sha1),
                "sha512" => Ok(Self::Sha512),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for HashListAlgorithm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for HashListAlgorithm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///A map from hashes to versions
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HashVersionMap(
        pub ::std::collections::HashMap<::std::string::String, Version>,
    );
    impl ::std::ops::Deref for HashVersionMap {
        type Target = ::std::collections::HashMap<::std::string::String, Version>;
        fn deref(&self) -> &::std::collections::HashMap<::std::string::String, Version> {
            &self.0
        }
    }
    impl ::std::convert::From<HashVersionMap>
    for ::std::collections::HashMap<::std::string::String, Version> {
        fn from(value: HashVersionMap) -> Self {
            value.0
        }
    }
    impl ::std::convert::From<
        ::std::collections::HashMap<::std::string::String, Version>,
    > for HashVersionMap {
        fn from(
            value: ::std::collections::HashMap<::std::string::String, Version>,
        ) -> Self {
            Self(value)
        }
    }
    ///`InvalidInputError`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct InvalidInputError {
        ///The contents of the error
        pub description: ::std::string::String,
        ///The name of the error
        pub error: ::std::string::String,
    }
    impl InvalidInputError {
        pub fn builder() -> builder::InvalidInputError {
            Default::default()
        }
    }
    ///A full license
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct License {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub body: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<::std::string::String>,
    }
    impl License {
        pub fn builder() -> builder::License {
            Default::default()
        }
    }
    ///A short overview of a license
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct LicenseTag {
        ///The full name of the license
        pub name: ::std::string::String,
        ///The short identifier of the license
        pub short: ::std::string::String,
    }
    impl LicenseTag {
        pub fn builder() -> builder::LicenseTag {
            Default::default()
        }
    }
    ///`LoaderTag`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct LoaderTag {
        ///The SVG icon of a loader
        pub icon: ::std::string::String,
        ///The name of the loader
        pub name: ::std::string::String,
        ///The project types that this loader is applicable to
        pub supported_project_types: ::std::vec::Vec<::std::string::String>,
    }
    impl LoaderTag {
        pub fn builder() -> builder::LoaderTag {
            Default::default()
        }
    }
    ///Deprecated - A message that a moderator sent regarding the project
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ModeratorMessage(pub ::std::option::Option<ModeratorMessageInner>);
    impl ::std::ops::Deref for ModeratorMessage {
        type Target = ::std::option::Option<ModeratorMessageInner>;
        fn deref(&self) -> &::std::option::Option<ModeratorMessageInner> {
            &self.0
        }
    }
    impl ::std::convert::From<ModeratorMessage>
    for ::std::option::Option<ModeratorMessageInner> {
        fn from(value: ModeratorMessage) -> Self {
            value.0
        }
    }
    impl ::std::convert::From<::std::option::Option<ModeratorMessageInner>>
    for ModeratorMessage {
        fn from(value: ::std::option::Option<ModeratorMessageInner>) -> Self {
            Self(value)
        }
    }
    ///Deprecated - A message that a moderator sent regarding the project
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ModeratorMessageInner {
        ///The longer body of the message that a moderator has left for the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub body: ::std::option::Option<::std::string::String>,
        ///The message that a moderator has left for the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub message: ::std::option::Option<::std::string::String>,
    }
    impl ModeratorMessageInner {
        pub fn builder() -> builder::ModeratorMessageInner {
            Default::default()
        }
    }
    ///`ModifiableProject`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ModifiableProject {
        ///A list of additional categories that the project also has. These are supplementary to the featured categories, and does not include them again.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub additional_categories: ::std::vec::Vec<::std::string::String>,
        ///A long form description of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub body: ::std::option::Option<::std::string::String>,
        ///A list of the featured categories that the project has.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub categories: ::std::vec::Vec<::std::string::String>,
        ///Deprecated - use `environment` instead.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub client_side: ::std::option::Option<ModifiableProjectClientSide>,
        ///A short sentence summarizing the project, no more than a sentence or two.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///An optional invite link to the project's discord.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub discord_url: ::std::option::Option<::std::string::String>,
        ///A list of donation links for the project
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub donation_urls: ::std::vec::Vec<ProjectDonationUrl>,
        ///An optional link to where to submit bugs or issues with the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub issues_url: ::std::option::Option<::std::string::String>,
        ///The SPDX license ID of a project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub license_id: ::std::option::Option<::std::string::String>,
        ///The URL to this license
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub license_url: ::std::option::Option<::std::string::String>,
        ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<ModifiableProjectRequestedStatus>,
        ///Deprecated - use `environment` instead.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub server_side: ::std::option::Option<ModifiableProjectServerSide>,
        ///The slug of a project, used for vanity URLs. Regex: ```^[\w!@$()`.+,"\-']{3,64}$```
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        ///An optional link to the source code of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub source_url: ::std::option::Option<::std::string::String>,
        ///The status of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<ModifiableProjectStatus>,
        ///The title or name of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<::std::string::String>,
        ///An optional link to the project's wiki page or other relevant information
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub wiki_url: ::std::option::Option<::std::string::String>,
    }
    impl ModifiableProject {
        pub fn builder() -> builder::ModifiableProject {
            Default::default()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum ModifiableProjectClientSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
    }
    impl ::std::fmt::Display for ModifiableProjectClientSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
            }
        }
    }
    impl ::std::str::FromStr for ModifiableProjectClientSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ModifiableProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ModifiableProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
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
    pub enum ModifiableProjectRequestedStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "draft")]
        Draft,
    }
    impl ::std::fmt::Display for ModifiableProjectRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Private => f.write_str("private"),
                Self::Draft => f.write_str("draft"),
            }
        }
    }
    impl ::std::str::FromStr for ModifiableProjectRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "unlisted" => Ok(Self::Unlisted),
                "private" => Ok(Self::Private),
                "draft" => Ok(Self::Draft),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ModifiableProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for ModifiableProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum ModifiableProjectServerSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
    }
    impl ::std::fmt::Display for ModifiableProjectServerSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
            }
        }
    }
    impl ::std::str::FromStr for ModifiableProjectServerSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ModifiableProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ModifiableProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The status of the project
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
    pub enum ModifiableProjectStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "rejected")]
        Rejected,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "processing")]
        Processing,
        #[serde(rename = "withheld")]
        Withheld,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for ModifiableProjectStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Rejected => f.write_str("rejected"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Processing => f.write_str("processing"),
                Self::Withheld => f.write_str("withheld"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Private => f.write_str("private"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ModifiableProjectStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "rejected" => Ok(Self::Rejected),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "processing" => Ok(Self::Processing),
                "withheld" => Ok(Self::Withheld),
                "scheduled" => Ok(Self::Scheduled),
                "private" => Ok(Self::Private),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ModifiableProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ModifiableProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`ModifyTeamMemberBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ModifyTeamMemberBody {
        ///The order of the team member.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub ordering: ::std::option::Option<i64>,
        ///The split of payouts going to this user. The proportion of payouts they get is their split divided by the sum of the splits of all members.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub payouts_split: ::std::option::Option<i64>,
        /**The user's permissions in bitfield format

In order from first to tenth bit, the bits are:
- UPLOAD_VERSION
- DELETE_VERSION
- EDIT_DETAILS
- EDIT_BODY
- MANAGE_INVITES
- REMOVE_MEMBER
- EDIT_MEMBER
- DELETE_PROJECT
- VIEW_ANALYTICS
- VIEW_PAYOUTS
*/
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub permissions: ::std::option::Option<i64>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub role: ::std::option::Option<::std::string::String>,
    }
    impl ModifyTeamMemberBody {
        pub fn builder() -> builder::ModifyTeamMemberBody {
            Default::default()
        }
    }
    ///`NonSearchProject`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct NonSearchProject {
        ///A list of additional categories that the project also has. These are supplementary to the featured categories, and does not include them again.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub additional_categories: ::std::vec::Vec<::std::string::String>,
        ///A long form description of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub body: ::std::option::Option<::std::string::String>,
        ///A list of the featured categories that the project has.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub categories: ::std::vec::Vec<::std::string::String>,
        ///Deprecated - use `environment` instead.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub client_side: ::std::option::Option<NonSearchProjectClientSide>,
        ///A short sentence summarizing the project, no more than a sentence or two.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///An optional invite link to the project's discord.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub discord_url: ::std::option::Option<::std::string::String>,
        ///A list of donation links for the project
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub donation_urls: ::std::vec::Vec<ProjectDonationUrl>,
        ///An optional link to where to submit bugs or issues with the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub issues_url: ::std::option::Option<::std::string::String>,
        ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<NonSearchProjectRequestedStatus>,
        ///Deprecated - use `environment` instead.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub server_side: ::std::option::Option<NonSearchProjectServerSide>,
        ///The slug of a project, used for vanity URLs. Regex: ```^[\w!@$()`.+,"\-']{3,64}$```
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        ///An optional link to the source code of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub source_url: ::std::option::Option<::std::string::String>,
        ///The status of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<NonSearchProjectStatus>,
        ///The title or name of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<::std::string::String>,
        ///An optional link to the project's wiki page or other relevant information
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub wiki_url: ::std::option::Option<::std::string::String>,
    }
    impl NonSearchProject {
        pub fn builder() -> builder::NonSearchProject {
            Default::default()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum NonSearchProjectClientSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
    }
    impl ::std::fmt::Display for NonSearchProjectClientSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
            }
        }
    }
    impl ::std::str::FromStr for NonSearchProjectClientSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for NonSearchProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for NonSearchProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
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
    pub enum NonSearchProjectRequestedStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "draft")]
        Draft,
    }
    impl ::std::fmt::Display for NonSearchProjectRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Private => f.write_str("private"),
                Self::Draft => f.write_str("draft"),
            }
        }
    }
    impl ::std::str::FromStr for NonSearchProjectRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "unlisted" => Ok(Self::Unlisted),
                "private" => Ok(Self::Private),
                "draft" => Ok(Self::Draft),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for NonSearchProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for NonSearchProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum NonSearchProjectServerSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
    }
    impl ::std::fmt::Display for NonSearchProjectServerSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
            }
        }
    }
    impl ::std::str::FromStr for NonSearchProjectServerSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for NonSearchProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for NonSearchProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The status of the project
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
    pub enum NonSearchProjectStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "rejected")]
        Rejected,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "processing")]
        Processing,
        #[serde(rename = "withheld")]
        Withheld,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for NonSearchProjectStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Rejected => f.write_str("rejected"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Processing => f.write_str("processing"),
                Self::Withheld => f.write_str("withheld"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Private => f.write_str("private"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for NonSearchProjectStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "rejected" => Ok(Self::Rejected),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "processing" => Ok(Self::Processing),
                "withheld" => Ok(Self::Withheld),
                "scheduled" => Ok(Self::Scheduled),
                "private" => Ok(Self::Private),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for NonSearchProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for NonSearchProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`Notification`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Notification {
        ///A list of actions that can be performed
        pub actions: ::std::vec::Vec<NotificationAction>,
        ///The time at which the notification was created
        pub created: ::std::string::String,
        ///The id of the notification
        pub id: ::std::string::String,
        ///A link to the related project or version
        pub link: ::std::string::String,
        ///Whether the notification has been read or not
        pub read: bool,
        ///The body text of the notification
        pub text: ::std::string::String,
        ///The title of the notification
        pub title: ::std::string::String,
        ///The type of notification
        #[serde(rename = "type", skip_serializing_if = "::std::option::Option::is_none")]
        pub type_: ::std::option::Option<NotificationType>,
        ///The id of the user who received the notification
        pub user_id: ::std::string::String,
    }
    impl Notification {
        pub fn builder() -> builder::Notification {
            Default::default()
        }
    }
    ///An action that can be performed on a notification
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct NotificationAction {
        ///The HTTP code and path to request in order to perform this action.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub action_route: ::std::vec::Vec<::std::string::String>,
        ///The friendly name for this action
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<::std::string::String>,
    }
    impl NotificationAction {
        pub fn builder() -> builder::NotificationAction {
            Default::default()
        }
    }
    ///The type of notification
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
    pub enum NotificationType {
        #[serde(rename = "project_update")]
        ProjectUpdate,
        #[serde(rename = "team_invite")]
        TeamInvite,
        #[serde(rename = "status_change")]
        StatusChange,
        #[serde(rename = "moderator_message")]
        ModeratorMessage,
    }
    impl ::std::fmt::Display for NotificationType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ProjectUpdate => f.write_str("project_update"),
                Self::TeamInvite => f.write_str("team_invite"),
                Self::StatusChange => f.write_str("status_change"),
                Self::ModeratorMessage => f.write_str("moderator_message"),
            }
        }
    }
    impl ::std::str::FromStr for NotificationType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "project_update" => Ok(Self::ProjectUpdate),
                "team_invite" => Ok(Self::TeamInvite),
                "status_change" => Ok(Self::StatusChange),
                "moderator_message" => Ok(Self::ModeratorMessage),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for NotificationType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for NotificationType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`PatchProjectsBody`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct PatchProjectsBody {
        ///Add all of the additional categories specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub add_additional_categories: ::std::vec::Vec<::std::string::String>,
        ///Add all of the categories specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub add_categories: ::std::vec::Vec<::std::string::String>,
        ///Add all of the donation links specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub add_donation_urls: ::std::vec::Vec<ProjectDonationUrl>,
        ///Set all of the additional categories to the categories specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub additional_categories: ::std::vec::Vec<::std::string::String>,
        ///Set all of the categories to the categories specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub categories: ::std::vec::Vec<::std::string::String>,
        ///An optional invite link to the projects' discord
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub discord_url: ::std::option::Option<::std::string::String>,
        ///Set all of the donation links to the donation links specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub donation_urls: ::std::vec::Vec<ProjectDonationUrl>,
        ///An optional link to where to submit bugs or issues with the projects
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub issues_url: ::std::option::Option<::std::string::String>,
        ///Remove all of the additional categories specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub remove_additional_categories: ::std::vec::Vec<::std::string::String>,
        ///Remove all of the categories specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub remove_categories: ::std::vec::Vec<::std::string::String>,
        ///Remove all of the donation links specified here
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub remove_donation_urls: ::std::vec::Vec<ProjectDonationUrl>,
        ///An optional link to the source code of the projects
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub source_url: ::std::option::Option<::std::string::String>,
        ///An optional link to the projects' wiki page or other relevant information
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub wiki_url: ::std::option::Option<::std::string::String>,
    }
    impl PatchProjectsBody {
        pub fn builder() -> builder::PatchProjectsBody {
            Default::default()
        }
    }
    ///`Project`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Project {
        ///A list of additional categories that the project also has. These are supplementary to the featured categories, and does not include them again.
        pub additional_categories: ::std::vec::Vec<::std::string::String>,
        ///The date the project was first published
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub approved: ::std::option::Option<::std::string::String>,
        ///A long form description of the project
        pub body: ::std::string::String,
        ///Deprecated - The link to the long description of the project. Always null, only kept for legacy compatibility.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub body_url: ::std::option::Option<::std::string::String>,
        ///A list of the featured categories that the project has.
        pub categories: ::std::vec::Vec<::std::string::String>,
        ///Deprecated - use `environment` instead.
        pub client_side: ProjectClientSide,
        ///The RGB color of the project, automatically generated from the project icon
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub color: ::std::option::Option<i64>,
        ///A short sentence summarizing the project, no more than a sentence or two.
        pub description: ::std::string::String,
        ///An optional invite link to the project's discord.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub discord_url: ::std::option::Option<::std::string::String>,
        ///A list of donation links for the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub donation_urls: ::std::option::Option<::std::vec::Vec<ProjectDonationUrl>>,
        ///The total number of downloads of the project
        pub downloads: i64,
        ///All the environments that versions of this project support. Not in any particular order, we recommend using the environment information on a version instead. For an explanation of each environment, see the blog post here: https://modrinth.com/news/article/new-environments/#new-system
        pub environment: ::std::vec::Vec<EnvironmentEnum>,
        ///The total number of users following the project
        pub followers: i64,
        ///A list of images that have been uploaded to the project's gallery
        pub gallery: ::std::vec::Vec<GalleryImage>,
        ///A list of all of the game versions supported by the project
        pub game_versions: ::std::vec::Vec<::std::string::String>,
        ///The URL of the project's icon
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub icon_url: ::std::option::Option<::std::string::String>,
        ///The ID of the project, encoded as a base62 string
        pub id: ::std::string::String,
        ///An optional link to where to submit bugs or issues with the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub issues_url: ::std::option::Option<::std::string::String>,
        pub license: ProjectLicense,
        ///A list of all of the loaders supported by the project. These vary based on project type.
        pub loaders: ::std::vec::Vec<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub moderator_message: ::std::option::Option<ModeratorMessage>,
        pub monetization_status: ProjectMonetizationStatus,
        ///The ID of the organization that owns this project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub organization: ::std::option::Option<::std::string::String>,
        ///The project type of the project
        pub project_type: ProjectProjectType,
        ///The date the project was created
        pub published: ::std::string::String,
        ///The date the project's status was submitted to moderators for review
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub queued: ::std::option::Option<::std::string::String>,
        ///The URL of the project's icon without CDN transforms applied
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub raw_icon_url: ::std::option::Option<::std::string::String>,
        ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<ProjectRequestedStatus>,
        ///Deprecated - use `environment` instead.
        pub server_side: ProjectServerSide,
        ///The slug of a project, used for vanity URLs. Regex: ```^[\w!@$()`.+,"\-']{3,64}$```
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        ///An optional link to the source code of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub source_url: ::std::option::Option<::std::string::String>,
        ///The status of the project
        pub status: ProjectStatus,
        ///The ID of the team that has ownership of this project
        pub team: ::std::string::String,
        ///The ID of the moderation thread associated with this project
        pub thread_id: ::std::string::String,
        ///The title or name of the project
        pub title: ::std::string::String,
        ///The date the latest version of the project was created
        pub updated: ::std::string::String,
        ///A list of the version IDs of the project
        pub versions: ::std::vec::Vec<::std::string::String>,
        ///An optional link to the project's wiki page or other relevant information
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub wiki_url: ::std::option::Option<::std::string::String>,
    }
    impl Project {
        pub fn builder() -> builder::Project {
            Default::default()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum ProjectClientSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for ProjectClientSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectClientSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`ProjectDependencyList`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ProjectDependencyList {
        ///Projects that the project depends upon
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub projects: ::std::vec::Vec<Project>,
        ///Versions that the project depends upon
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub versions: ::std::vec::Vec<Version>,
    }
    impl ProjectDependencyList {
        pub fn builder() -> builder::ProjectDependencyList {
            Default::default()
        }
    }
    ///`ProjectDonationUrl`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ProjectDonationUrl {
        ///The ID of the donation platform
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<::std::string::String>,
        ///The donation platform this link is to
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub platform: ::std::option::Option<::std::string::String>,
        ///The URL of the donation platform and user
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub url: ::std::option::Option<::std::string::String>,
    }
    impl ProjectDonationUrl {
        pub fn builder() -> builder::ProjectDonationUrl {
            Default::default()
        }
    }
    ///`ProjectIdentifier`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ProjectIdentifier {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<::std::string::String>,
    }
    impl ProjectIdentifier {
        pub fn builder() -> builder::ProjectIdentifier {
            Default::default()
        }
    }
    ///The license of the project
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct ProjectLicense {
        ///The SPDX license ID of a project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<::std::string::String>,
        ///The long name of a license
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        ///The URL to this license
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub url: ::std::option::Option<::std::string::String>,
    }
    impl ProjectLicense {
        pub fn builder() -> builder::ProjectLicense {
            Default::default()
        }
    }
    ///`ProjectMonetizationStatus`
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
    pub enum ProjectMonetizationStatus {
        #[serde(rename = "monetized")]
        Monetized,
        #[serde(rename = "demonetized")]
        Demonetized,
        #[serde(rename = "force-demonetized")]
        ForceDemonetized,
    }
    impl ::std::fmt::Display for ProjectMonetizationStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Monetized => f.write_str("monetized"),
                Self::Demonetized => f.write_str("demonetized"),
                Self::ForceDemonetized => f.write_str("force-demonetized"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectMonetizationStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "monetized" => Ok(Self::Monetized),
                "demonetized" => Ok(Self::Demonetized),
                "force-demonetized" => Ok(Self::ForceDemonetized),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectMonetizationStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectMonetizationStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The project type of the project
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
    pub enum ProjectProjectType {
        #[serde(rename = "mod")]
        Mod,
        #[serde(rename = "modpack")]
        Modpack,
        #[serde(rename = "resourcepack")]
        Resourcepack,
        #[serde(rename = "shader")]
        Shader,
    }
    impl ::std::fmt::Display for ProjectProjectType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Mod => f.write_str("mod"),
                Self::Modpack => f.write_str("modpack"),
                Self::Resourcepack => f.write_str("resourcepack"),
                Self::Shader => f.write_str("shader"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectProjectType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "mod" => Ok(Self::Mod),
                "modpack" => Ok(Self::Modpack),
                "resourcepack" => Ok(Self::Resourcepack),
                "shader" => Ok(Self::Shader),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectProjectType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectProjectType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The requested status when submitting for review or scheduling the project for release. Approved status refers to "Public" visibility.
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
    pub enum ProjectRequestedStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "draft")]
        Draft,
    }
    impl ::std::fmt::Display for ProjectRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Private => f.write_str("private"),
                Self::Draft => f.write_str("draft"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "unlisted" => Ok(Self::Unlisted),
                "private" => Ok(Self::Private),
                "draft" => Ok(Self::Draft),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`ProjectResult`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ProjectResult {
        ///All project types across every version of the project, unlike `project_type` which only reflects a version-specific type
        pub all_project_types: ::std::vec::Vec<ProjectResultAllProjectTypesItem>,
        ///The username of the project's author
        pub author: ::std::string::String,
        ///The ID of the project's author
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub author_id: ::std::option::Option<::std::string::String>,
        ///A list of the featured categories that the project has.
        pub categories: ::std::vec::Vec<::std::string::String>,
        ///Deprecated - use `environment` instead. The client side support of the project
        pub client_side: ProjectResultClientSide,
        ///The RGB color of the project, automatically generated from the project icon
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub color: ::std::option::Option<i64>,
        ///The date the project was created
        pub date_created: ::std::string::String,
        ///The date the latest version of the project was created
        pub date_modified: ::std::string::String,
        ///A short sentence summarizing the project, no more than a sentence or two.
        pub description: ::std::string::String,
        ///Disclosures listed on the project.
        pub disclosure_types: ::std::vec::Vec<DisclosureTypeEnum>,
        ///A list of the featured categories that the project has. Equivalent to `categories` on the project itself.
        pub display_categories: ::std::vec::Vec<::std::string::String>,
        ///The total number of downloads of the project
        pub downloads: i64,
        ///All the environments that versions of this project support. Not in any particular order, we recommend using the environment information on a version instead. For an explanation of each environment, see the blog post here: https://modrinth.com/news/article/new-environments/#new-system
        pub environment: ::std::vec::Vec<EnvironmentEnum>,
        ///The featured gallery image of the project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub featured_gallery: ::std::option::Option<::std::string::String>,
        ///The total number of users following the project
        pub follows: i64,
        ///A list of images that have been uploaded to the project's gallery
        pub gallery: ::std::vec::Vec<::std::string::String>,
        ///The URL of the project's icon
        pub icon_url: ::std::string::String,
        ///The ID of the latest version of the project
        pub latest_version: ::std::string::String,
        ///The SPDX license ID of a project
        pub license: ::std::string::String,
        ///The name of the organization that owns this project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub organization: ::std::option::Option<::std::string::String>,
        ///The ID of the organization that owns this project
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub organization_id: ::std::option::Option<::std::string::String>,
        ///The ID of the project, encoded as a base62 string
        pub project_id: ::std::string::String,
        ///The project type of the project
        pub project_type: ProjectResultProjectType,
        ///Deprecated - use `environment` instead. The server side support of the project
        pub server_side: ProjectResultServerSide,
        ///The slug of a project, used for vanity URLs. Regex: ```^[\w!@$()`.+,"\-']{3,64}$```
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub slug: ::std::option::Option<::std::string::String>,
        ///The title or name of the project
        pub title: ::std::string::String,
        ///A list of the minecraft versions supported by the project
        pub versions: ::std::vec::Vec<::std::string::String>,
    }
    impl ProjectResult {
        pub fn builder() -> builder::ProjectResult {
            Default::default()
        }
    }
    ///`ProjectResultAllProjectTypesItem`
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
    pub enum ProjectResultAllProjectTypesItem {
        #[serde(rename = "mod")]
        Mod,
        #[serde(rename = "resourcepack")]
        Resourcepack,
        #[serde(rename = "datapack")]
        Datapack,
        #[serde(rename = "shader")]
        Shader,
        #[serde(rename = "modpack")]
        Modpack,
        #[serde(rename = "plugin")]
        Plugin,
    }
    impl ::std::fmt::Display for ProjectResultAllProjectTypesItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Mod => f.write_str("mod"),
                Self::Resourcepack => f.write_str("resourcepack"),
                Self::Datapack => f.write_str("datapack"),
                Self::Shader => f.write_str("shader"),
                Self::Modpack => f.write_str("modpack"),
                Self::Plugin => f.write_str("plugin"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectResultAllProjectTypesItem {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "mod" => Ok(Self::Mod),
                "resourcepack" => Ok(Self::Resourcepack),
                "datapack" => Ok(Self::Datapack),
                "shader" => Ok(Self::Shader),
                "modpack" => Ok(Self::Modpack),
                "plugin" => Ok(Self::Plugin),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectResultAllProjectTypesItem {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for ProjectResultAllProjectTypesItem {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Deprecated - use `environment` instead. The client side support of the project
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
    pub enum ProjectResultClientSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for ProjectResultClientSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectResultClientSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectResultClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectResultClientSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The project type of the project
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
    pub enum ProjectResultProjectType {
        #[serde(rename = "mod")]
        Mod,
        #[serde(rename = "modpack")]
        Modpack,
        #[serde(rename = "resourcepack")]
        Resourcepack,
        #[serde(rename = "shader")]
        Shader,
    }
    impl ::std::fmt::Display for ProjectResultProjectType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Mod => f.write_str("mod"),
                Self::Modpack => f.write_str("modpack"),
                Self::Resourcepack => f.write_str("resourcepack"),
                Self::Shader => f.write_str("shader"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectResultProjectType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "mod" => Ok(Self::Mod),
                "modpack" => Ok(Self::Modpack),
                "resourcepack" => Ok(Self::Resourcepack),
                "shader" => Ok(Self::Shader),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectResultProjectType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectResultProjectType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Deprecated - use `environment` instead. The server side support of the project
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
    pub enum ProjectResultServerSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for ProjectResultServerSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectResultServerSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectResultServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectResultServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Deprecated - use `environment` instead.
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
    pub enum ProjectServerSide {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "unsupported")]
        Unsupported,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for ProjectServerSide {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Unsupported => f.write_str("unsupported"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectServerSide {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "unsupported" => Ok(Self::Unsupported),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectServerSide {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The status of the project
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
    pub enum ProjectStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "rejected")]
        Rejected,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "processing")]
        Processing,
        #[serde(rename = "withheld")]
        Withheld,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for ProjectStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Rejected => f.write_str("rejected"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Processing => f.write_str("processing"),
                Self::Withheld => f.write_str("withheld"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Private => f.write_str("private"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ProjectStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "rejected" => Ok(Self::Rejected),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "processing" => Ok(Self::Processing),
                "withheld" => Ok(Self::Withheld),
                "scheduled" => Ok(Self::Scheduled),
                "private" => Ok(Self::Private),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ProjectStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`Report`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Report {
        ///The extended explanation of the report
        pub body: ::std::string::String,
        ///Whether the report is resolved
        pub closed: bool,
        ///The time at which the report was created
        pub created: ::std::string::String,
        ///The ID of the report
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<::std::string::String>,
        ///The ID of the item (project, version, or user) being reported
        pub item_id: ::std::string::String,
        ///The type of the item being reported
        pub item_type: ReportItemType,
        ///The type of the report being sent
        pub report_type: ::std::string::String,
        ///The ID of the user who reported the item
        pub reporter: ::std::string::String,
        ///The ID of the moderation thread associated with this report
        pub thread_id: ::std::string::String,
    }
    impl Report {
        pub fn builder() -> builder::Report {
            Default::default()
        }
    }
    ///The type of the item being reported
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
    pub enum ReportItemType {
        #[serde(rename = "project")]
        Project,
        #[serde(rename = "user")]
        User,
        #[serde(rename = "version")]
        Version,
    }
    impl ::std::fmt::Display for ReportItemType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Project => f.write_str("project"),
                Self::User => f.write_str("user"),
                Self::Version => f.write_str("version"),
            }
        }
    }
    impl ::std::str::FromStr for ReportItemType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "project" => Ok(Self::Project),
                "user" => Ok(Self::User),
                "version" => Ok(Self::Version),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ReportItemType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ReportItemType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`Schedule`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Schedule {
        ///The requested status when scheduling the project for release
        pub requested_status: ScheduleRequestedStatus,
        pub time: ::std::string::String,
    }
    impl Schedule {
        pub fn builder() -> builder::Schedule {
            Default::default()
        }
    }
    ///The requested status when scheduling the project for release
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
    pub enum ScheduleRequestedStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "draft")]
        Draft,
    }
    impl ::std::fmt::Display for ScheduleRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Private => f.write_str("private"),
                Self::Draft => f.write_str("draft"),
            }
        }
    }
    impl ::std::str::FromStr for ScheduleRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "unlisted" => Ok(Self::Unlisted),
                "private" => Ok(Self::Private),
                "draft" => Ok(Self::Draft),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ScheduleRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ScheduleRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`SearchProjectsIndex`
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
    pub enum SearchProjectsIndex {
        #[serde(rename = "relevance")]
        Relevance,
        #[serde(rename = "downloads")]
        Downloads,
        #[serde(rename = "follows")]
        Follows,
        #[serde(rename = "newest")]
        Newest,
        #[serde(rename = "updated")]
        Updated,
    }
    impl ::std::fmt::Display for SearchProjectsIndex {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Relevance => f.write_str("relevance"),
                Self::Downloads => f.write_str("downloads"),
                Self::Follows => f.write_str("follows"),
                Self::Newest => f.write_str("newest"),
                Self::Updated => f.write_str("updated"),
            }
        }
    }
    impl ::std::str::FromStr for SearchProjectsIndex {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "relevance" => Ok(Self::Relevance),
                "downloads" => Ok(Self::Downloads),
                "follows" => Ok(Self::Follows),
                "newest" => Ok(Self::Newest),
                "updated" => Ok(Self::Updated),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for SearchProjectsIndex {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for SearchProjectsIndex {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::default::Default for SearchProjectsIndex {
        fn default() -> Self {
            SearchProjectsIndex::Relevance
        }
    }
    ///`SearchResults`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct SearchResults {
        ///The list of results
        pub hits: ::std::vec::Vec<ProjectResult>,
        ///The number of results that were returned by the query
        pub limit: i64,
        ///The number of results that were skipped by the query
        pub offset: i64,
        ///The total number of results that match the query
        pub total_hits: i64,
    }
    impl SearchResults {
        pub fn builder() -> builder::SearchResults {
            Default::default()
        }
    }
    ///`Statistics`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct Statistics {
        ///Number of authors (users with projects) on Modrinth
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub authors: ::std::option::Option<i64>,
        ///Number of version files on Modrinth
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub files: ::std::option::Option<i64>,
        ///Number of projects on Modrinth
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub projects: ::std::option::Option<i64>,
        ///Number of versions on Modrinth
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub versions: ::std::option::Option<i64>,
    }
    impl Statistics {
        pub fn builder() -> builder::Statistics {
            Default::default()
        }
    }
    ///`TeamMember`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct TeamMember {
        ///Whether or not the user has accepted to be on the team (requires authorization to view)
        pub accepted: bool,
        ///The order of the team member.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub ordering: ::std::option::Option<i64>,
        ///The split of payouts going to this user. The proportion of payouts they get is their split divided by the sum of the splits of all members.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub payouts_split: ::std::option::Option<i64>,
        /**The user's permissions in bitfield format (requires authorization to view)

In order from first to tenth bit, the bits are:
- UPLOAD_VERSION
- DELETE_VERSION
- EDIT_DETAILS
- EDIT_BODY
- MANAGE_INVITES
- REMOVE_MEMBER
- EDIT_MEMBER
- DELETE_PROJECT
- VIEW_ANALYTICS
- VIEW_PAYOUTS
*/
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub permissions: ::std::option::Option<i64>,
        ///The user's role on the team
        pub role: ::std::string::String,
        ///The ID of the team this team member is a member of
        pub team_id: ::std::string::String,
        pub user: User,
    }
    impl TeamMember {
        pub fn builder() -> builder::TeamMember {
            Default::default()
        }
    }
    ///`Thread`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Thread {
        ///The ID of the thread
        pub id: ::std::string::String,
        pub members: ::std::vec::Vec<User>,
        pub messages: ::std::vec::Vec<ThreadMessage>,
        ///The ID of the associated project if a project thread
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub project_id: ::std::option::Option<::std::string::String>,
        ///The ID of the associated report if a report thread
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub report_id: ::std::option::Option<::std::string::String>,
        #[serde(rename = "type")]
        pub type_: ThreadType,
    }
    impl Thread {
        pub fn builder() -> builder::Thread {
            Default::default()
        }
    }
    ///`ThreadMessage`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ThreadMessage {
        ///The ID of the author
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub author_id: ::std::option::Option<::std::string::String>,
        pub body: ThreadMessageBody,
        ///The time at which the message was created
        pub created: ::std::string::String,
        ///The ID of the message itself
        pub id: ::std::string::String,
    }
    impl ThreadMessage {
        pub fn builder() -> builder::ThreadMessage {
            Default::default()
        }
    }
    ///The contents of the message. **Fields will vary depending on message type.**
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ThreadMessageBody {
        ///The actual message text. **Only present for `text` message type**
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub body: ::std::option::Option<::std::string::String>,
        ///The new status of the project. **Only present for `status_change` message type**
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub new_status: ::std::option::Option<ThreadMessageBodyNewStatus>,
        ///The old status of the project. **Only present for `status_change` message type**
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub old_status: ::std::option::Option<ThreadMessageBodyOldStatus>,
        ///Whether the message is only visible to moderators. **Only present for `text` message type**
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub private: ::std::option::Option<bool>,
        ///The ID of the message being replied to by this message. **Only present for `text` message type**
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub replying_to: ::std::option::Option<::std::string::String>,
        ///The type of message
        #[serde(rename = "type")]
        pub type_: ThreadMessageBodyType,
    }
    impl ThreadMessageBody {
        pub fn builder() -> builder::ThreadMessageBody {
            Default::default()
        }
    }
    ///The new status of the project. **Only present for `status_change` message type**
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
    pub enum ThreadMessageBodyNewStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "rejected")]
        Rejected,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "processing")]
        Processing,
        #[serde(rename = "withheld")]
        Withheld,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for ThreadMessageBodyNewStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Rejected => f.write_str("rejected"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Processing => f.write_str("processing"),
                Self::Withheld => f.write_str("withheld"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Private => f.write_str("private"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ThreadMessageBodyNewStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "rejected" => Ok(Self::Rejected),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "processing" => Ok(Self::Processing),
                "withheld" => Ok(Self::Withheld),
                "scheduled" => Ok(Self::Scheduled),
                "private" => Ok(Self::Private),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ThreadMessageBodyNewStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ThreadMessageBodyNewStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The old status of the project. **Only present for `status_change` message type**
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
    pub enum ThreadMessageBodyOldStatus {
        #[serde(rename = "approved")]
        Approved,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "rejected")]
        Rejected,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "processing")]
        Processing,
        #[serde(rename = "withheld")]
        Withheld,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for ThreadMessageBodyOldStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Approved => f.write_str("approved"),
                Self::Archived => f.write_str("archived"),
                Self::Rejected => f.write_str("rejected"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Processing => f.write_str("processing"),
                Self::Withheld => f.write_str("withheld"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Private => f.write_str("private"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ThreadMessageBodyOldStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "approved" => Ok(Self::Approved),
                "archived" => Ok(Self::Archived),
                "rejected" => Ok(Self::Rejected),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "processing" => Ok(Self::Processing),
                "withheld" => Ok(Self::Withheld),
                "scheduled" => Ok(Self::Scheduled),
                "private" => Ok(Self::Private),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ThreadMessageBodyOldStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ThreadMessageBodyOldStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The type of message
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
    pub enum ThreadMessageBodyType {
        #[serde(rename = "status_change")]
        StatusChange,
        #[serde(rename = "text")]
        Text,
        #[serde(rename = "thread_closure")]
        ThreadClosure,
        #[serde(rename = "deleted")]
        Deleted,
    }
    impl ::std::fmt::Display for ThreadMessageBodyType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::StatusChange => f.write_str("status_change"),
                Self::Text => f.write_str("text"),
                Self::ThreadClosure => f.write_str("thread_closure"),
                Self::Deleted => f.write_str("deleted"),
            }
        }
    }
    impl ::std::str::FromStr for ThreadMessageBodyType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "status_change" => Ok(Self::StatusChange),
                "text" => Ok(Self::Text),
                "thread_closure" => Ok(Self::ThreadClosure),
                "deleted" => Ok(Self::Deleted),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ThreadMessageBodyType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ThreadMessageBodyType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`ThreadType`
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
    pub enum ThreadType {
        #[serde(rename = "project")]
        Project,
        #[serde(rename = "report")]
        Report,
        #[serde(rename = "direct_message")]
        DirectMessage,
    }
    impl ::std::fmt::Display for ThreadType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Project => f.write_str("project"),
                Self::Report => f.write_str("report"),
                Self::DirectMessage => f.write_str("direct_message"),
            }
        }
    }
    impl ::std::str::FromStr for ThreadType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "project" => Ok(Self::Project),
                "report" => Ok(Self::Report),
                "direct_message" => Ok(Self::DirectMessage),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ThreadType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ThreadType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`User`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct User {
        ///A list of authentication providers you have signed up for (only displayed if requesting your own account)
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub auth_providers: ::std::option::Option<
            ::std::vec::Vec<::std::string::String>,
        >,
        ///The user's avatar url
        pub avatar_url: ::std::string::String,
        /**Any badges applicable to this user. These are currently unused and undisplayed, and as such are subject to change

In order from first to seventh bit, the current bits are:
- (unused)
- EARLY_MODPACK_ADOPTER
- EARLY_RESPACK_ADOPTER
- EARLY_PLUGIN_ADOPTER
- ALPHA_TESTER
- CONTRIBUTOR
- TRANSLATOR
*/
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub badges: ::std::option::Option<i64>,
        ///A description of the user
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub bio: ::std::option::Option<::std::string::String>,
        ///The time at which the user was created
        pub created: ::std::string::String,
        ///The user's email (only displayed if requesting your own account). Requires `USER_READ_EMAIL` PAT scope.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<::std::string::String>,
        ///Whether your email is verified (only displayed if requesting your own account)
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub email_verified: ::std::option::Option<bool>,
        ///Deprecated - this is no longer public for security reasons and is always null
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub github_id: ::std::option::Option<i64>,
        ///Whether you have a password associated with your account (only displayed if requesting your own account)
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub has_password: ::std::option::Option<bool>,
        ///Whether you have TOTP two-factor authentication connected to your account (only displayed if requesting your own account)
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub has_totp: ::std::option::Option<bool>,
        ///The user's ID
        pub id: ::std::string::String,
        ///The user's display name
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub payout_data: ::std::option::Option<UserPayoutData>,
        ///The user's role
        pub role: UserRole,
        ///The user's username
        pub username: ::std::string::String,
    }
    impl User {
        pub fn builder() -> builder::User {
            Default::default()
        }
    }
    ///`UserIdentifier`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct UserIdentifier {
        pub user_id: ::std::string::String,
    }
    impl UserIdentifier {
        pub fn builder() -> builder::UserIdentifier {
            Default::default()
        }
    }
    ///Various data relating to the user's payouts status (you can only see your own)
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct UserPayoutData(pub ::std::option::Option<UserPayoutDataInner>);
    impl ::std::ops::Deref for UserPayoutData {
        type Target = ::std::option::Option<UserPayoutDataInner>;
        fn deref(&self) -> &::std::option::Option<UserPayoutDataInner> {
            &self.0
        }
    }
    impl ::std::convert::From<UserPayoutData>
    for ::std::option::Option<UserPayoutDataInner> {
        fn from(value: UserPayoutData) -> Self {
            value.0
        }
    }
    impl ::std::convert::From<::std::option::Option<UserPayoutDataInner>>
    for UserPayoutData {
        fn from(value: ::std::option::Option<UserPayoutDataInner>) -> Self {
            Self(value)
        }
    }
    ///Various data relating to the user's payouts status (you can only see your own)
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct UserPayoutDataInner {
        ///The payout balance available for the user to withdraw (note, you cannot modify this in a PATCH request)
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub balance: ::std::option::Option<i64>,
        ///The user's payout address
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub payout_address: ::std::option::Option<::std::string::String>,
        ///The wallet that the user has selected
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub payout_wallet: ::std::option::Option<UserPayoutDataInnerPayoutWallet>,
        ///The type of the user's wallet
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub payout_wallet_type: ::std::option::Option<
            UserPayoutDataInnerPayoutWalletType,
        >,
    }
    impl UserPayoutDataInner {
        pub fn builder() -> builder::UserPayoutDataInner {
            Default::default()
        }
    }
    ///The wallet that the user has selected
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
    pub enum UserPayoutDataInnerPayoutWallet {
        #[serde(rename = "paypal")]
        Paypal,
        #[serde(rename = "venmo")]
        Venmo,
    }
    impl ::std::fmt::Display for UserPayoutDataInnerPayoutWallet {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Paypal => f.write_str("paypal"),
                Self::Venmo => f.write_str("venmo"),
            }
        }
    }
    impl ::std::str::FromStr for UserPayoutDataInnerPayoutWallet {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "paypal" => Ok(Self::Paypal),
                "venmo" => Ok(Self::Venmo),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for UserPayoutDataInnerPayoutWallet {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for UserPayoutDataInnerPayoutWallet {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The type of the user's wallet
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
    pub enum UserPayoutDataInnerPayoutWalletType {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "phone")]
        Phone,
        #[serde(rename = "user_handle")]
        UserHandle,
    }
    impl ::std::fmt::Display for UserPayoutDataInnerPayoutWalletType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Phone => f.write_str("phone"),
                Self::UserHandle => f.write_str("user_handle"),
            }
        }
    }
    impl ::std::str::FromStr for UserPayoutDataInnerPayoutWalletType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "phone" => Ok(Self::Phone),
                "user_handle" => Ok(Self::UserHandle),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for UserPayoutDataInnerPayoutWalletType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for UserPayoutDataInnerPayoutWalletType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`UserPayoutHistory`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct UserPayoutHistory {
        ///The all-time balance accrued by this user in USD
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub all_time: ::std::option::Option<::std::string::String>,
        ///The amount in USD made by the user in the previous 30 days
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub last_month: ::std::option::Option<::std::string::String>,
        ///A history of all of the user's past transactions
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub payouts: ::std::vec::Vec<UserPayoutHistoryEntry>,
    }
    impl UserPayoutHistory {
        pub fn builder() -> builder::UserPayoutHistory {
            Default::default()
        }
    }
    ///`UserPayoutHistoryEntry`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct UserPayoutHistoryEntry {
        ///The amount of this transaction in USD
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub amount: ::std::option::Option<i64>,
        ///The date of this transaction
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<::std::string::String>,
        ///The status of this transaction
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<::std::string::String>,
    }
    impl UserPayoutHistoryEntry {
        pub fn builder() -> builder::UserPayoutHistoryEntry {
            Default::default()
        }
    }
    ///The user's role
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
    pub enum UserRole {
        #[serde(rename = "admin")]
        Admin,
        #[serde(rename = "moderator")]
        Moderator,
        #[serde(rename = "developer")]
        Developer,
    }
    impl ::std::fmt::Display for UserRole {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Admin => f.write_str("admin"),
                Self::Moderator => f.write_str("moderator"),
                Self::Developer => f.write_str("developer"),
            }
        }
    }
    impl ::std::str::FromStr for UserRole {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "admin" => Ok(Self::Admin),
                "moderator" => Ok(Self::Moderator),
                "developer" => Ok(Self::Developer),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for UserRole {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for UserRole {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`Version`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Version {
        ///The ID of the author who published this version
        pub author_id: ::std::string::String,
        ///The changelog for this version
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub changelog: ::std::option::Option<::std::string::String>,
        ///A link to the changelog for this version. Always null, only kept for legacy compatibility.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub changelog_url: ::std::option::Option<::std::string::String>,
        pub date_published: ::std::string::String,
        ///A list of specific versions of projects that this version depends on
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub dependencies: ::std::vec::Vec<VersionDependency>,
        ///The number of times this version has been downloaded
        pub downloads: i64,
        pub environment: EnvironmentEnum,
        ///Whether the version is featured or not
        pub featured: bool,
        ///A list of files available for download for this version
        pub files: ::std::vec::Vec<VersionFile>,
        ///A list of versions of Minecraft that this version supports
        pub game_versions: ::std::vec::Vec<::std::string::String>,
        ///The ID of the version, encoded as a base62 string
        pub id: ::std::string::String,
        ///The mod loaders that this version supports. In case of resource packs, use "minecraft"
        pub loaders: ::std::vec::Vec<::std::string::String>,
        ///The name of this version
        pub name: ::std::string::String,
        ///The ID of the project this version is for
        pub project_id: ::std::string::String,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub requested_status: ::std::option::Option<VersionRequestedStatus>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<VersionStatus>,
        ///The version number. Ideally will follow semantic versioning
        pub version_number: ::std::string::String,
        ///The release channel for this version
        pub version_type: VersionVersionType,
    }
    impl Version {
        pub fn builder() -> builder::Version {
            Default::default()
        }
    }
    ///`VersionDependency`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct VersionDependency {
        ///The type of dependency that this version has
        pub dependency_type: VersionDependencyDependencyType,
        ///The file name of the dependency, mostly used for showing external dependencies on modpacks
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub file_name: ::std::option::Option<::std::string::String>,
        ///The ID of the project that this version depends on
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub project_id: ::std::option::Option<::std::string::String>,
        ///The ID of the version that this version depends on
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub version_id: ::std::option::Option<::std::string::String>,
    }
    impl VersionDependency {
        pub fn builder() -> builder::VersionDependency {
            Default::default()
        }
    }
    ///The type of dependency that this version has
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
    pub enum VersionDependencyDependencyType {
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "optional")]
        Optional,
        #[serde(rename = "incompatible")]
        Incompatible,
        #[serde(rename = "embedded")]
        Embedded,
    }
    impl ::std::fmt::Display for VersionDependencyDependencyType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Required => f.write_str("required"),
                Self::Optional => f.write_str("optional"),
                Self::Incompatible => f.write_str("incompatible"),
                Self::Embedded => f.write_str("embedded"),
            }
        }
    }
    impl ::std::str::FromStr for VersionDependencyDependencyType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "required" => Ok(Self::Required),
                "optional" => Ok(Self::Optional),
                "incompatible" => Ok(Self::Incompatible),
                "embedded" => Ok(Self::Embedded),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for VersionDependencyDependencyType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String>
    for VersionDependencyDependencyType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`VersionFile`
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct VersionFile {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub file_type: ::std::option::Option<FileTypeEnum>,
        ///The name of the file
        pub filename: ::std::string::String,
        pub hashes: VersionFileHashes,
        ///Whether this file is the primary one for its version. Only a maximum of one file per version will have this set to true. If there are not any primary files, it can be inferred that the first file is the primary one.
        pub primary: bool,
        ///The size of the file in bytes
        pub size: i64,
        ///A direct link to the file
        pub url: ::std::string::String,
    }
    impl VersionFile {
        pub fn builder() -> builder::VersionFile {
            Default::default()
        }
    }
    ///A map of hashes of the file. The key is the hashing algorithm and the value is the string version of the hash.
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
    pub struct VersionFileHashes {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub sha1: ::std::option::Option<::std::string::String>,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pub sha512: ::std::option::Option<::std::string::String>,
    }
    impl VersionFileHashes {
        pub fn builder() -> builder::VersionFileHashes {
            Default::default()
        }
    }
    ///`VersionFromHashAlgorithm`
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
    pub enum VersionFromHashAlgorithm {
        #[serde(rename = "sha1")]
        Sha1,
        #[serde(rename = "sha512")]
        Sha512,
    }
    impl ::std::fmt::Display for VersionFromHashAlgorithm {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Sha1 => f.write_str("sha1"),
                Self::Sha512 => f.write_str("sha512"),
            }
        }
    }
    impl ::std::str::FromStr for VersionFromHashAlgorithm {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "sha1" => Ok(Self::Sha1),
                "sha512" => Ok(Self::Sha512),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for VersionFromHashAlgorithm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for VersionFromHashAlgorithm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::default::Default for VersionFromHashAlgorithm {
        fn default() -> Self {
            VersionFromHashAlgorithm::Sha1
        }
    }
    ///`VersionRequestedStatus`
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
    pub enum VersionRequestedStatus {
        #[serde(rename = "listed")]
        Listed,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
    }
    impl ::std::fmt::Display for VersionRequestedStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Listed => f.write_str("listed"),
                Self::Archived => f.write_str("archived"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
            }
        }
    }
    impl ::std::str::FromStr for VersionRequestedStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "listed" => Ok(Self::Listed),
                "archived" => Ok(Self::Archived),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for VersionRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for VersionRequestedStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///`VersionStatus`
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
    pub enum VersionStatus {
        #[serde(rename = "listed")]
        Listed,
        #[serde(rename = "archived")]
        Archived,
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "unlisted")]
        Unlisted,
        #[serde(rename = "scheduled")]
        Scheduled,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::fmt::Display for VersionStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Listed => f.write_str("listed"),
                Self::Archived => f.write_str("archived"),
                Self::Draft => f.write_str("draft"),
                Self::Unlisted => f.write_str("unlisted"),
                Self::Scheduled => f.write_str("scheduled"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for VersionStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "listed" => Ok(Self::Listed),
                "archived" => Ok(Self::Archived),
                "draft" => Ok(Self::Draft),
                "unlisted" => Ok(Self::Unlisted),
                "scheduled" => Ok(Self::Scheduled),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for VersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for VersionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The release channel for this version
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
    pub enum VersionVersionType {
        #[serde(rename = "release")]
        Release,
        #[serde(rename = "beta")]
        Beta,
        #[serde(rename = "alpha")]
        Alpha,
    }
    impl ::std::fmt::Display for VersionVersionType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Release => f.write_str("release"),
                Self::Beta => f.write_str("beta"),
                Self::Alpha => f.write_str("alpha"),
            }
        }
    }
    impl ::std::str::FromStr for VersionVersionType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "release" => Ok(Self::Release),
                "beta" => Ok(Self::Beta),
                "alpha" => Ok(Self::Alpha),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for VersionVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for VersionVersionType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    /// Types for composing complex structures.
    pub mod builder {
        #[derive(Clone, Debug)]
        pub struct AuthError {
            description: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            error: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for AuthError {
            fn default() -> Self {
                Self {
                    description: Err("no value supplied for description".to_string()),
                    error: Err("no value supplied for error".to_string()),
                }
            }
        }
        impl AuthError {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for description: {e}")
                    });
                self
            }
            pub fn error<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.error = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for error: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<AuthError> for super::AuthError {
            type Error = super::error::ConversionError;
            fn try_from(
                value: AuthError,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    error: value.error?,
                })
            }
        }
        impl ::std::convert::From<super::AuthError> for AuthError {
            fn from(value: super::AuthError) -> Self {
                Self {
                    description: Ok(value.description),
                    error: Ok(value.error),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct BaseVersion {
            changelog: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            dependencies: ::std::result::Result<
                ::std::vec::Vec<super::VersionDependency>,
                ::std::string::String,
            >,
            featured: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            game_versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            loaders: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::BaseVersionRequestedStatus>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::BaseVersionStatus>,
                ::std::string::String,
            >,
            version_number: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            version_type: ::std::result::Result<
                ::std::option::Option<super::BaseVersionVersionType>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for BaseVersion {
            fn default() -> Self {
                Self {
                    changelog: Ok(Default::default()),
                    dependencies: Ok(Default::default()),
                    featured: Ok(Default::default()),
                    game_versions: Ok(Default::default()),
                    loaders: Ok(Default::default()),
                    name: Ok(Default::default()),
                    requested_status: Ok(Default::default()),
                    status: Ok(Default::default()),
                    version_number: Ok(Default::default()),
                    version_type: Ok(Default::default()),
                }
            }
        }
        impl BaseVersion {
            pub fn changelog<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.changelog = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for changelog: {e}")
                    });
                self
            }
            pub fn dependencies<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VersionDependency>>,
                T::Error: ::std::fmt::Display,
            {
                self.dependencies = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for dependencies: {e}")
                    });
                self
            }
            pub fn featured<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.featured = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for featured: {e}")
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
            pub fn loaders<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.loaders = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for loaders: {e}")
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
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::BaseVersionRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::BaseVersionStatus>,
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
            pub fn version_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.version_number = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for version_number: {e}"
                        )
                    });
                self
            }
            pub fn version_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::BaseVersionVersionType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.version_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<BaseVersion> for super::BaseVersion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: BaseVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    changelog: value.changelog?,
                    dependencies: value.dependencies?,
                    featured: value.featured?,
                    game_versions: value.game_versions?,
                    loaders: value.loaders?,
                    name: value.name?,
                    requested_status: value.requested_status?,
                    status: value.status?,
                    version_number: value.version_number?,
                    version_type: value.version_type?,
                })
            }
        }
        impl ::std::convert::From<super::BaseVersion> for BaseVersion {
            fn from(value: super::BaseVersion) -> Self {
                Self {
                    changelog: Ok(value.changelog),
                    dependencies: Ok(value.dependencies),
                    featured: Ok(value.featured),
                    game_versions: Ok(value.game_versions),
                    loaders: Ok(value.loaders),
                    name: Ok(value.name),
                    requested_status: Ok(value.requested_status),
                    status: Ok(value.status),
                    version_number: Ok(value.version_number),
                    version_type: Ok(value.version_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct CategoryTag {
            header: ::std::result::Result<::std::string::String, ::std::string::String>,
            icon: ::std::result::Result<::std::string::String, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            project_type: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for CategoryTag {
            fn default() -> Self {
                Self {
                    header: Err("no value supplied for header".to_string()),
                    icon: Err("no value supplied for icon".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    project_type: Err("no value supplied for project_type".to_string()),
                }
            }
        }
        impl CategoryTag {
            pub fn header<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.header = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for header: {e}")
                    });
                self
            }
            pub fn icon<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.icon = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for icon: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn project_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.project_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<CategoryTag> for super::CategoryTag {
            type Error = super::error::ConversionError;
            fn try_from(
                value: CategoryTag,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    header: value.header?,
                    icon: value.icon?,
                    name: value.name?,
                    project_type: value.project_type?,
                })
            }
        }
        impl ::std::convert::From<super::CategoryTag> for CategoryTag {
            fn from(value: super::CategoryTag) -> Self {
                Self {
                    header: Ok(value.header),
                    icon: Ok(value.icon),
                    name: Ok(value.name),
                    project_type: Ok(value.project_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct CreatableProject {
            additional_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            body: ::std::result::Result<::std::string::String, ::std::string::String>,
            categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            client_side: ::std::result::Result<
                super::CreatableProjectClientSide,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            discord_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            donation_urls: ::std::result::Result<
                ::std::vec::Vec<super::ProjectDonationUrl>,
                ::std::string::String,
            >,
            gallery_items: ::std::result::Result<
                ::std::vec::Vec<super::CreatableProjectGalleryItem>,
                ::std::string::String,
            >,
            initial_versions: ::std::result::Result<
                ::std::vec::Vec<super::EditableVersion>,
                ::std::string::String,
            >,
            is_draft: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            issues_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            license_id: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            license_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            project_type: ::std::result::Result<
                super::CreatableProjectProjectType,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::CreatableProjectRequestedStatus>,
                ::std::string::String,
            >,
            server_side: ::std::result::Result<
                super::CreatableProjectServerSide,
                ::std::string::String,
            >,
            slug: ::std::result::Result<::std::string::String, ::std::string::String>,
            source_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::CreatableProjectStatus>,
                ::std::string::String,
            >,
            title: ::std::result::Result<::std::string::String, ::std::string::String>,
            wiki_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for CreatableProject {
            fn default() -> Self {
                Self {
                    additional_categories: Ok(Default::default()),
                    body: Err("no value supplied for body".to_string()),
                    categories: Err("no value supplied for categories".to_string()),
                    client_side: Err("no value supplied for client_side".to_string()),
                    description: Err("no value supplied for description".to_string()),
                    discord_url: Ok(Default::default()),
                    donation_urls: Ok(Default::default()),
                    gallery_items: Ok(Default::default()),
                    initial_versions: Ok(Default::default()),
                    is_draft: Ok(Default::default()),
                    issues_url: Ok(Default::default()),
                    license_id: Err("no value supplied for license_id".to_string()),
                    license_url: Ok(Default::default()),
                    project_type: Err("no value supplied for project_type".to_string()),
                    requested_status: Ok(Default::default()),
                    server_side: Err("no value supplied for server_side".to_string()),
                    slug: Err("no value supplied for slug".to_string()),
                    source_url: Ok(Default::default()),
                    status: Ok(Default::default()),
                    title: Err("no value supplied for title".to_string()),
                    wiki_url: Ok(Default::default()),
                }
            }
        }
        impl CreatableProject {
            pub fn additional_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.additional_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for additional_categories: {e}"
                        )
                    });
                self
            }
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.categories = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for categories: {e}")
                    });
                self
            }
            pub fn client_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::CreatableProjectClientSide>,
                T::Error: ::std::fmt::Display,
            {
                self.client_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for client_side: {e}")
                    });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for description: {e}")
                    });
                self
            }
            pub fn discord_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.discord_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for discord_url: {e}")
                    });
                self
            }
            pub fn donation_urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ProjectDonationUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.donation_urls = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for donation_urls: {e}")
                    });
                self
            }
            pub fn gallery_items<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::CreatableProjectGalleryItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.gallery_items = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for gallery_items: {e}")
                    });
                self
            }
            pub fn initial_versions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::EditableVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.initial_versions = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for initial_versions: {e}"
                        )
                    });
                self
            }
            pub fn is_draft<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_draft = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for is_draft: {e}")
                    });
                self
            }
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
            pub fn license_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.license_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for license_id: {e}")
                    });
                self
            }
            pub fn license_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.license_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for license_url: {e}")
                    });
                self
            }
            pub fn project_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::CreatableProjectProjectType>,
                T::Error: ::std::fmt::Display,
            {
                self.project_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_type: {e}")
                    });
                self
            }
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::CreatableProjectRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn server_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::CreatableProjectServerSide>,
                T::Error: ::std::fmt::Display,
            {
                self.server_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for server_side: {e}")
                    });
                self
            }
            pub fn slug<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.slug = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for slug: {e}")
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
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::CreatableProjectStatus>,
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
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for title: {e}")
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
        impl ::std::convert::TryFrom<CreatableProject> for super::CreatableProject {
            type Error = super::error::ConversionError;
            fn try_from(
                value: CreatableProject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    additional_categories: value.additional_categories?,
                    body: value.body?,
                    categories: value.categories?,
                    client_side: value.client_side?,
                    description: value.description?,
                    discord_url: value.discord_url?,
                    donation_urls: value.donation_urls?,
                    gallery_items: value.gallery_items?,
                    initial_versions: value.initial_versions?,
                    is_draft: value.is_draft?,
                    issues_url: value.issues_url?,
                    license_id: value.license_id?,
                    license_url: value.license_url?,
                    project_type: value.project_type?,
                    requested_status: value.requested_status?,
                    server_side: value.server_side?,
                    slug: value.slug?,
                    source_url: value.source_url?,
                    status: value.status?,
                    title: value.title?,
                    wiki_url: value.wiki_url?,
                })
            }
        }
        impl ::std::convert::From<super::CreatableProject> for CreatableProject {
            fn from(value: super::CreatableProject) -> Self {
                Self {
                    additional_categories: Ok(value.additional_categories),
                    body: Ok(value.body),
                    categories: Ok(value.categories),
                    client_side: Ok(value.client_side),
                    description: Ok(value.description),
                    discord_url: Ok(value.discord_url),
                    donation_urls: Ok(value.donation_urls),
                    gallery_items: Ok(value.gallery_items),
                    initial_versions: Ok(value.initial_versions),
                    is_draft: Ok(value.is_draft),
                    issues_url: Ok(value.issues_url),
                    license_id: Ok(value.license_id),
                    license_url: Ok(value.license_url),
                    project_type: Ok(value.project_type),
                    requested_status: Ok(value.requested_status),
                    server_side: Ok(value.server_side),
                    slug: Ok(value.slug),
                    source_url: Ok(value.source_url),
                    status: Ok(value.status),
                    title: Ok(value.title),
                    wiki_url: Ok(value.wiki_url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct CreatableProjectGalleryItemInner {
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            featured: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            item: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ordering: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for CreatableProjectGalleryItemInner {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    featured: Ok(Default::default()),
                    item: Ok(Default::default()),
                    ordering: Ok(Default::default()),
                    title: Ok(Default::default()),
                }
            }
        }
        impl CreatableProjectGalleryItemInner {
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
            pub fn featured<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.featured = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for featured: {e}")
                    });
                self
            }
            pub fn item<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.item = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for item: {e}")
                    });
                self
            }
            pub fn ordering<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.ordering = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for ordering: {e}")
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
        }
        impl ::std::convert::TryFrom<CreatableProjectGalleryItemInner>
        for super::CreatableProjectGalleryItemInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: CreatableProjectGalleryItemInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    featured: value.featured?,
                    item: value.item?,
                    ordering: value.ordering?,
                    title: value.title?,
                })
            }
        }
        impl ::std::convert::From<super::CreatableProjectGalleryItemInner>
        for CreatableProjectGalleryItemInner {
            fn from(value: super::CreatableProjectGalleryItemInner) -> Self {
                Self {
                    description: Ok(value.description),
                    featured: Ok(value.featured),
                    item: Ok(value.item),
                    ordering: Ok(value.ordering),
                    title: Ok(value.title),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct CreatableReport {
            body: ::std::result::Result<::std::string::String, ::std::string::String>,
            item_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            item_type: ::std::result::Result<
                super::CreatableReportItemType,
                ::std::string::String,
            >,
            report_type: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for CreatableReport {
            fn default() -> Self {
                Self {
                    body: Err("no value supplied for body".to_string()),
                    item_id: Err("no value supplied for item_id".to_string()),
                    item_type: Err("no value supplied for item_type".to_string()),
                    report_type: Err("no value supplied for report_type".to_string()),
                }
            }
        }
        impl CreatableReport {
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn item_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.item_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for item_id: {e}")
                    });
                self
            }
            pub fn item_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::CreatableReportItemType>,
                T::Error: ::std::fmt::Display,
            {
                self.item_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for item_type: {e}")
                    });
                self
            }
            pub fn report_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.report_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for report_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<CreatableReport> for super::CreatableReport {
            type Error = super::error::ConversionError;
            fn try_from(
                value: CreatableReport,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    body: value.body?,
                    item_id: value.item_id?,
                    item_type: value.item_type?,
                    report_type: value.report_type?,
                })
            }
        }
        impl ::std::convert::From<super::CreatableReport> for CreatableReport {
            fn from(value: super::CreatableReport) -> Self {
                Self {
                    body: Ok(value.body),
                    item_id: Ok(value.item_id),
                    item_type: Ok(value.item_type),
                    report_type: Ok(value.report_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct CreatableVersion {
            changelog: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            dependencies: ::std::result::Result<
                ::std::vec::Vec<super::VersionDependency>,
                ::std::string::String,
            >,
            environment: ::std::result::Result<
                ::std::option::Option<super::EnvironmentInputEnum>,
                ::std::string::String,
            >,
            featured: ::std::result::Result<bool, ::std::string::String>,
            file_parts: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            file_types: ::std::result::Result<
                ::std::collections::HashMap<::std::string::String, super::FileTypeEnum>,
                ::std::string::String,
            >,
            game_versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            loaders: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            primary_file: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            project_id: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::CreatableVersionRequestedStatus>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::CreatableVersionStatus>,
                ::std::string::String,
            >,
            version_number: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            version_type: ::std::result::Result<
                super::CreatableVersionVersionType,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for CreatableVersion {
            fn default() -> Self {
                Self {
                    changelog: Ok(Default::default()),
                    dependencies: Err("no value supplied for dependencies".to_string()),
                    environment: Ok(Default::default()),
                    featured: Err("no value supplied for featured".to_string()),
                    file_parts: Err("no value supplied for file_parts".to_string()),
                    file_types: Ok(Default::default()),
                    game_versions: Err(
                        "no value supplied for game_versions".to_string(),
                    ),
                    loaders: Err("no value supplied for loaders".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    primary_file: Ok(Default::default()),
                    project_id: Err("no value supplied for project_id".to_string()),
                    requested_status: Ok(Default::default()),
                    status: Ok(Default::default()),
                    version_number: Err(
                        "no value supplied for version_number".to_string(),
                    ),
                    version_type: Err("no value supplied for version_type".to_string()),
                }
            }
        }
        impl CreatableVersion {
            pub fn changelog<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.changelog = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for changelog: {e}")
                    });
                self
            }
            pub fn dependencies<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VersionDependency>>,
                T::Error: ::std::fmt::Display,
            {
                self.dependencies = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for dependencies: {e}")
                    });
                self
            }
            pub fn environment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::EnvironmentInputEnum>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.environment = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for environment: {e}")
                    });
                self
            }
            pub fn featured<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.featured = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for featured: {e}")
                    });
                self
            }
            pub fn file_parts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_parts = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_parts: {e}")
                    });
                self
            }
            pub fn file_types<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::FileTypeEnum,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.file_types = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_types: {e}")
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
            pub fn loaders<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.loaders = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for loaders: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn primary_file<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.primary_file = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for primary_file: {e}")
                    });
                self
            }
            pub fn project_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.project_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_id: {e}")
                    });
                self
            }
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::CreatableVersionRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::CreatableVersionStatus>,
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
            pub fn version_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.version_number = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for version_number: {e}"
                        )
                    });
                self
            }
            pub fn version_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::CreatableVersionVersionType>,
                T::Error: ::std::fmt::Display,
            {
                self.version_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<CreatableVersion> for super::CreatableVersion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: CreatableVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    changelog: value.changelog?,
                    dependencies: value.dependencies?,
                    environment: value.environment?,
                    featured: value.featured?,
                    file_parts: value.file_parts?,
                    file_types: value.file_types?,
                    game_versions: value.game_versions?,
                    loaders: value.loaders?,
                    name: value.name?,
                    primary_file: value.primary_file?,
                    project_id: value.project_id?,
                    requested_status: value.requested_status?,
                    status: value.status?,
                    version_number: value.version_number?,
                    version_type: value.version_type?,
                })
            }
        }
        impl ::std::convert::From<super::CreatableVersion> for CreatableVersion {
            fn from(value: super::CreatableVersion) -> Self {
                Self {
                    changelog: Ok(value.changelog),
                    dependencies: Ok(value.dependencies),
                    environment: Ok(value.environment),
                    featured: Ok(value.featured),
                    file_parts: Ok(value.file_parts),
                    file_types: Ok(value.file_types),
                    game_versions: Ok(value.game_versions),
                    loaders: Ok(value.loaders),
                    name: Ok(value.name),
                    primary_file: Ok(value.primary_file),
                    project_id: Ok(value.project_id),
                    requested_status: Ok(value.requested_status),
                    status: Ok(value.status),
                    version_number: Ok(value.version_number),
                    version_type: Ok(value.version_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct CreateProjectBody {
            data: ::std::result::Result<super::CreatableProject, ::std::string::String>,
            icon: ::std::result::Result<
                ::std::option::Option<super::CreateProjectBodyIcon>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for CreateProjectBody {
            fn default() -> Self {
                Self {
                    data: Err("no value supplied for data".to_string()),
                    icon: Ok(Default::default()),
                }
            }
        }
        impl CreateProjectBody {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::CreatableProject>,
                T::Error: ::std::fmt::Display,
            {
                self.data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for data: {e}")
                    });
                self
            }
            pub fn icon<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::CreateProjectBodyIcon>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.icon = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for icon: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<CreateProjectBody> for super::CreateProjectBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: CreateProjectBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    data: value.data?,
                    icon: value.icon?,
                })
            }
        }
        impl ::std::convert::From<super::CreateProjectBody> for CreateProjectBody {
            fn from(value: super::CreateProjectBody) -> Self {
                Self {
                    data: Ok(value.data),
                    icon: Ok(value.icon),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct CreateVersionBody {
            data: ::std::result::Result<super::CreatableVersion, ::std::string::String>,
        }
        impl ::std::default::Default for CreateVersionBody {
            fn default() -> Self {
                Self {
                    data: Err("no value supplied for data".to_string()),
                }
            }
        }
        impl CreateVersionBody {
            pub fn data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::CreatableVersion>,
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
        impl ::std::convert::TryFrom<CreateVersionBody> for super::CreateVersionBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: CreateVersionBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { data: value.data? })
            }
        }
        impl ::std::convert::From<super::CreateVersionBody> for CreateVersionBody {
            fn from(value: super::CreateVersionBody) -> Self {
                Self { data: Ok(value.data) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct DonationPlatformTag {
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            short: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for DonationPlatformTag {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                    short: Err("no value supplied for short".to_string()),
                }
            }
        }
        impl DonationPlatformTag {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn short<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.short = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for short: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<DonationPlatformTag>
        for super::DonationPlatformTag {
            type Error = super::error::ConversionError;
            fn try_from(
                value: DonationPlatformTag,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    short: value.short?,
                })
            }
        }
        impl ::std::convert::From<super::DonationPlatformTag> for DonationPlatformTag {
            fn from(value: super::DonationPlatformTag) -> Self {
                Self {
                    name: Ok(value.name),
                    short: Ok(value.short),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct EditableFileType {
            algorithm: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            file_type: ::std::result::Result<super::FileTypeEnum, ::std::string::String>,
            hash: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for EditableFileType {
            fn default() -> Self {
                Self {
                    algorithm: Err("no value supplied for algorithm".to_string()),
                    file_type: Err("no value supplied for file_type".to_string()),
                    hash: Err("no value supplied for hash".to_string()),
                }
            }
        }
        impl EditableFileType {
            pub fn algorithm<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.algorithm = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for algorithm: {e}")
                    });
                self
            }
            pub fn file_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::FileTypeEnum>,
                T::Error: ::std::fmt::Display,
            {
                self.file_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_type: {e}")
                    });
                self
            }
            pub fn hash<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.hash = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for hash: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<EditableFileType> for super::EditableFileType {
            type Error = super::error::ConversionError;
            fn try_from(
                value: EditableFileType,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    algorithm: value.algorithm?,
                    file_type: value.file_type?,
                    hash: value.hash?,
                })
            }
        }
        impl ::std::convert::From<super::EditableFileType> for EditableFileType {
            fn from(value: super::EditableFileType) -> Self {
                Self {
                    algorithm: Ok(value.algorithm),
                    file_type: Ok(value.file_type),
                    hash: Ok(value.hash),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct EditableProject {
            additional_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            body: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            client_side: ::std::result::Result<
                ::std::option::Option<super::EditableProjectClientSide>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            discord_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            donation_urls: ::std::result::Result<
                ::std::vec::Vec<super::ProjectDonationUrl>,
                ::std::string::String,
            >,
            issues_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            license_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            license_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            moderation_message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            moderation_message_body: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::EditableProjectRequestedStatus>,
                ::std::string::String,
            >,
            server_side: ::std::result::Result<
                ::std::option::Option<super::EditableProjectServerSide>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            source_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::EditableProjectStatus>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            wiki_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for EditableProject {
            fn default() -> Self {
                Self {
                    additional_categories: Ok(Default::default()),
                    body: Ok(Default::default()),
                    categories: Ok(Default::default()),
                    client_side: Ok(Default::default()),
                    description: Ok(Default::default()),
                    discord_url: Ok(Default::default()),
                    donation_urls: Ok(Default::default()),
                    issues_url: Ok(Default::default()),
                    license_id: Ok(Default::default()),
                    license_url: Ok(Default::default()),
                    moderation_message: Ok(Default::default()),
                    moderation_message_body: Ok(Default::default()),
                    requested_status: Ok(Default::default()),
                    server_side: Ok(Default::default()),
                    slug: Ok(Default::default()),
                    source_url: Ok(Default::default()),
                    status: Ok(Default::default()),
                    title: Ok(Default::default()),
                    wiki_url: Ok(Default::default()),
                }
            }
        }
        impl EditableProject {
            pub fn additional_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.additional_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for additional_categories: {e}"
                        )
                    });
                self
            }
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.categories = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for categories: {e}")
                    });
                self
            }
            pub fn client_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::EditableProjectClientSide>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.client_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for client_side: {e}")
                    });
                self
            }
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
            pub fn discord_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.discord_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for discord_url: {e}")
                    });
                self
            }
            pub fn donation_urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ProjectDonationUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.donation_urls = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for donation_urls: {e}")
                    });
                self
            }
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
            pub fn license_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.license_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for license_id: {e}")
                    });
                self
            }
            pub fn license_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.license_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for license_url: {e}")
                    });
                self
            }
            pub fn moderation_message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.moderation_message = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for moderation_message: {e}"
                        )
                    });
                self
            }
            pub fn moderation_message_body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.moderation_message_body = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for moderation_message_body: {e}"
                        )
                    });
                self
            }
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::EditableProjectRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn server_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::EditableProjectServerSide>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.server_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for server_side: {e}")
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
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::EditableProjectStatus>,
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
        impl ::std::convert::TryFrom<EditableProject> for super::EditableProject {
            type Error = super::error::ConversionError;
            fn try_from(
                value: EditableProject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    additional_categories: value.additional_categories?,
                    body: value.body?,
                    categories: value.categories?,
                    client_side: value.client_side?,
                    description: value.description?,
                    discord_url: value.discord_url?,
                    donation_urls: value.donation_urls?,
                    issues_url: value.issues_url?,
                    license_id: value.license_id?,
                    license_url: value.license_url?,
                    moderation_message: value.moderation_message?,
                    moderation_message_body: value.moderation_message_body?,
                    requested_status: value.requested_status?,
                    server_side: value.server_side?,
                    slug: value.slug?,
                    source_url: value.source_url?,
                    status: value.status?,
                    title: value.title?,
                    wiki_url: value.wiki_url?,
                })
            }
        }
        impl ::std::convert::From<super::EditableProject> for EditableProject {
            fn from(value: super::EditableProject) -> Self {
                Self {
                    additional_categories: Ok(value.additional_categories),
                    body: Ok(value.body),
                    categories: Ok(value.categories),
                    client_side: Ok(value.client_side),
                    description: Ok(value.description),
                    discord_url: Ok(value.discord_url),
                    donation_urls: Ok(value.donation_urls),
                    issues_url: Ok(value.issues_url),
                    license_id: Ok(value.license_id),
                    license_url: Ok(value.license_url),
                    moderation_message: Ok(value.moderation_message),
                    moderation_message_body: Ok(value.moderation_message_body),
                    requested_status: Ok(value.requested_status),
                    server_side: Ok(value.server_side),
                    slug: Ok(value.slug),
                    source_url: Ok(value.source_url),
                    status: Ok(value.status),
                    title: Ok(value.title),
                    wiki_url: Ok(value.wiki_url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct EditableUser {
            bio: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            email: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            payout_data: ::std::result::Result<
                ::std::option::Option<super::UserPayoutData>,
                ::std::string::String,
            >,
            username: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for EditableUser {
            fn default() -> Self {
                Self {
                    bio: Ok(Default::default()),
                    email: Ok(Default::default()),
                    name: Ok(Default::default()),
                    payout_data: Ok(Default::default()),
                    username: Err("no value supplied for username".to_string()),
                }
            }
        }
        impl EditableUser {
            pub fn bio<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bio = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for bio: {e}")
                    });
                self
            }
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for email: {e}")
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
            pub fn payout_data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::UserPayoutData>>,
                T::Error: ::std::fmt::Display,
            {
                self.payout_data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for payout_data: {e}")
                    });
                self
            }
            pub fn username<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.username = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for username: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<EditableUser> for super::EditableUser {
            type Error = super::error::ConversionError;
            fn try_from(
                value: EditableUser,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bio: value.bio?,
                    email: value.email?,
                    name: value.name?,
                    payout_data: value.payout_data?,
                    username: value.username?,
                })
            }
        }
        impl ::std::convert::From<super::EditableUser> for EditableUser {
            fn from(value: super::EditableUser) -> Self {
                Self {
                    bio: Ok(value.bio),
                    email: Ok(value.email),
                    name: Ok(value.name),
                    payout_data: Ok(value.payout_data),
                    username: Ok(value.username),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct EditableVersion {
            changelog: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            dependencies: ::std::result::Result<
                ::std::vec::Vec<super::VersionDependency>,
                ::std::string::String,
            >,
            featured: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            file_types: ::std::result::Result<
                ::std::vec::Vec<super::EditableFileType>,
                ::std::string::String,
            >,
            game_versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            loaders: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            primary_file: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::EditableVersionRequestedStatus>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::EditableVersionStatus>,
                ::std::string::String,
            >,
            version_number: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            version_type: ::std::result::Result<
                ::std::option::Option<super::EditableVersionVersionType>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for EditableVersion {
            fn default() -> Self {
                Self {
                    changelog: Ok(Default::default()),
                    dependencies: Ok(Default::default()),
                    featured: Ok(Default::default()),
                    file_types: Ok(Default::default()),
                    game_versions: Ok(Default::default()),
                    loaders: Ok(Default::default()),
                    name: Ok(Default::default()),
                    primary_file: Ok(Default::default()),
                    requested_status: Ok(Default::default()),
                    status: Ok(Default::default()),
                    version_number: Ok(Default::default()),
                    version_type: Ok(Default::default()),
                }
            }
        }
        impl EditableVersion {
            pub fn changelog<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.changelog = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for changelog: {e}")
                    });
                self
            }
            pub fn dependencies<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VersionDependency>>,
                T::Error: ::std::fmt::Display,
            {
                self.dependencies = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for dependencies: {e}")
                    });
                self
            }
            pub fn featured<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.featured = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for featured: {e}")
                    });
                self
            }
            pub fn file_types<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::EditableFileType>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_types = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_types: {e}")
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
            pub fn loaders<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.loaders = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for loaders: {e}")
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
            pub fn primary_file<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.primary_file = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for primary_file: {e}")
                    });
                self
            }
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::EditableVersionRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::EditableVersionStatus>,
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
            pub fn version_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.version_number = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for version_number: {e}"
                        )
                    });
                self
            }
            pub fn version_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::EditableVersionVersionType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.version_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<EditableVersion> for super::EditableVersion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: EditableVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    changelog: value.changelog?,
                    dependencies: value.dependencies?,
                    featured: value.featured?,
                    file_types: value.file_types?,
                    game_versions: value.game_versions?,
                    loaders: value.loaders?,
                    name: value.name?,
                    primary_file: value.primary_file?,
                    requested_status: value.requested_status?,
                    status: value.status?,
                    version_number: value.version_number?,
                    version_type: value.version_type?,
                })
            }
        }
        impl ::std::convert::From<super::EditableVersion> for EditableVersion {
            fn from(value: super::EditableVersion) -> Self {
                Self {
                    changelog: Ok(value.changelog),
                    dependencies: Ok(value.dependencies),
                    featured: Ok(value.featured),
                    file_types: Ok(value.file_types),
                    game_versions: Ok(value.game_versions),
                    loaders: Ok(value.loaders),
                    name: Ok(value.name),
                    primary_file: Ok(value.primary_file),
                    requested_status: Ok(value.requested_status),
                    status: Ok(value.status),
                    version_number: Ok(value.version_number),
                    version_type: Ok(value.version_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ForgeUpdateCheckerPromos {
            version_latest: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            version_recommended: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ForgeUpdateCheckerPromos {
            fn default() -> Self {
                Self {
                    version_latest: Ok(Default::default()),
                    version_recommended: Ok(Default::default()),
                }
            }
        }
        impl ForgeUpdateCheckerPromos {
            pub fn version_latest<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.version_latest = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for version_latest: {e}"
                        )
                    });
                self
            }
            pub fn version_recommended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.version_recommended = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for version_recommended: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<ForgeUpdateCheckerPromos>
        for super::ForgeUpdateCheckerPromos {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ForgeUpdateCheckerPromos,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    version_latest: value.version_latest?,
                    version_recommended: value.version_recommended?,
                })
            }
        }
        impl ::std::convert::From<super::ForgeUpdateCheckerPromos>
        for ForgeUpdateCheckerPromos {
            fn from(value: super::ForgeUpdateCheckerPromos) -> Self {
                Self {
                    version_latest: Ok(value.version_latest),
                    version_recommended: Ok(value.version_recommended),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ForgeUpdates {
            homepage: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            promos: ::std::result::Result<
                ::std::option::Option<super::ForgeUpdateCheckerPromos>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ForgeUpdates {
            fn default() -> Self {
                Self {
                    homepage: Ok(Default::default()),
                    promos: Ok(Default::default()),
                }
            }
        }
        impl ForgeUpdates {
            pub fn homepage<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.homepage = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for homepage: {e}")
                    });
                self
            }
            pub fn promos<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ForgeUpdateCheckerPromos>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.promos = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for promos: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<ForgeUpdates> for super::ForgeUpdates {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ForgeUpdates,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    homepage: value.homepage?,
                    promos: value.promos?,
                })
            }
        }
        impl ::std::convert::From<super::ForgeUpdates> for ForgeUpdates {
            fn from(value: super::ForgeUpdates) -> Self {
                Self {
                    homepage: Ok(value.homepage),
                    promos: Ok(value.promos),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GalleryImageInner {
            created: ::std::result::Result<::std::string::String, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            featured: ::std::result::Result<bool, ::std::string::String>,
            ordering: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            url: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for GalleryImageInner {
            fn default() -> Self {
                Self {
                    created: Err("no value supplied for created".to_string()),
                    description: Ok(Default::default()),
                    featured: Err("no value supplied for featured".to_string()),
                    ordering: Ok(Default::default()),
                    title: Ok(Default::default()),
                    url: Err("no value supplied for url".to_string()),
                }
            }
        }
        impl GalleryImageInner {
            pub fn created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.created = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for created: {e}")
                    });
                self
            }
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
            pub fn featured<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.featured = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for featured: {e}")
                    });
                self
            }
            pub fn ordering<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.ordering = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for ordering: {e}")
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
                T: ::std::convert::TryInto<::std::string::String>,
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
        impl ::std::convert::TryFrom<GalleryImageInner> for super::GalleryImageInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GalleryImageInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created: value.created?,
                    description: value.description?,
                    featured: value.featured?,
                    ordering: value.ordering?,
                    title: value.title?,
                    url: value.url?,
                })
            }
        }
        impl ::std::convert::From<super::GalleryImageInner> for GalleryImageInner {
            fn from(value: super::GalleryImageInner) -> Self {
                Self {
                    created: Ok(value.created),
                    description: Ok(value.description),
                    featured: Ok(value.featured),
                    ordering: Ok(value.ordering),
                    title: Ok(value.title),
                    url: Ok(value.url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GameVersionTag {
            date: ::std::result::Result<::std::string::String, ::std::string::String>,
            major: ::std::result::Result<bool, ::std::string::String>,
            version: ::std::result::Result<::std::string::String, ::std::string::String>,
            version_type: ::std::result::Result<
                super::GameVersionTagVersionType,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GameVersionTag {
            fn default() -> Self {
                Self {
                    date: Err("no value supplied for date".to_string()),
                    major: Err("no value supplied for major".to_string()),
                    version: Err("no value supplied for version".to_string()),
                    version_type: Err("no value supplied for version_type".to_string()),
                }
            }
        }
        impl GameVersionTag {
            pub fn date<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.date = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date: {e}")
                    });
                self
            }
            pub fn major<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.major = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for major: {e}")
                    });
                self
            }
            pub fn version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.version = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version: {e}")
                    });
                self
            }
            pub fn version_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::GameVersionTagVersionType>,
                T::Error: ::std::fmt::Display,
            {
                self.version_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GameVersionTag> for super::GameVersionTag {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GameVersionTag,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    date: value.date?,
                    major: value.major?,
                    version: value.version?,
                    version_type: value.version_type?,
                })
            }
        }
        impl ::std::convert::From<super::GameVersionTag> for GameVersionTag {
            fn from(value: super::GameVersionTag) -> Self {
                Self {
                    date: Ok(value.date),
                    major: Ok(value.major),
                    version: Ok(value.version),
                    version_type: Ok(value.version_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetLatestVersionFromHashBody {
            game_versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            loaders: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            version_types: ::std::result::Result<
                ::std::vec::Vec<super::GetLatestVersionFromHashBodyVersionTypesItem>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetLatestVersionFromHashBody {
            fn default() -> Self {
                Self {
                    game_versions: Err(
                        "no value supplied for game_versions".to_string(),
                    ),
                    loaders: Err("no value supplied for loaders".to_string()),
                    version_types: Ok(Default::default()),
                }
            }
        }
        impl GetLatestVersionFromHashBody {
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
            pub fn loaders<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.loaders = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for loaders: {e}")
                    });
                self
            }
            pub fn version_types<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::GetLatestVersionFromHashBodyVersionTypesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.version_types = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_types: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetLatestVersionFromHashBody>
        for super::GetLatestVersionFromHashBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetLatestVersionFromHashBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    game_versions: value.game_versions?,
                    loaders: value.loaders?,
                    version_types: value.version_types?,
                })
            }
        }
        impl ::std::convert::From<super::GetLatestVersionFromHashBody>
        for GetLatestVersionFromHashBody {
            fn from(value: super::GetLatestVersionFromHashBody) -> Self {
                Self {
                    game_versions: Ok(value.game_versions),
                    loaders: Ok(value.loaders),
                    version_types: Ok(value.version_types),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct GetLatestVersionsFromHashesBody {
            algorithm: ::std::result::Result<
                super::GetLatestVersionsFromHashesBodyAlgorithm,
                ::std::string::String,
            >,
            game_versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            hashes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            loaders: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            version_types: ::std::result::Result<
                ::std::vec::Vec<super::GetLatestVersionsFromHashesBodyVersionTypesItem>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for GetLatestVersionsFromHashesBody {
            fn default() -> Self {
                Self {
                    algorithm: Err("no value supplied for algorithm".to_string()),
                    game_versions: Err(
                        "no value supplied for game_versions".to_string(),
                    ),
                    hashes: Err("no value supplied for hashes".to_string()),
                    loaders: Err("no value supplied for loaders".to_string()),
                    version_types: Ok(Default::default()),
                }
            }
        }
        impl GetLatestVersionsFromHashesBody {
            pub fn algorithm<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::GetLatestVersionsFromHashesBodyAlgorithm,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.algorithm = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for algorithm: {e}")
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
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.hashes = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for hashes: {e}")
                    });
                self
            }
            pub fn loaders<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.loaders = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for loaders: {e}")
                    });
                self
            }
            pub fn version_types<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<
                        super::GetLatestVersionsFromHashesBodyVersionTypesItem,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.version_types = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_types: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<GetLatestVersionsFromHashesBody>
        for super::GetLatestVersionsFromHashesBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: GetLatestVersionsFromHashesBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    algorithm: value.algorithm?,
                    game_versions: value.game_versions?,
                    hashes: value.hashes?,
                    loaders: value.loaders?,
                    version_types: value.version_types?,
                })
            }
        }
        impl ::std::convert::From<super::GetLatestVersionsFromHashesBody>
        for GetLatestVersionsFromHashesBody {
            fn from(value: super::GetLatestVersionsFromHashesBody) -> Self {
                Self {
                    algorithm: Ok(value.algorithm),
                    game_versions: Ok(value.game_versions),
                    hashes: Ok(value.hashes),
                    loaders: Ok(value.loaders),
                    version_types: Ok(value.version_types),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct HashList {
            algorithm: ::std::result::Result<
                super::HashListAlgorithm,
                ::std::string::String,
            >,
            hashes: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for HashList {
            fn default() -> Self {
                Self {
                    algorithm: Err("no value supplied for algorithm".to_string()),
                    hashes: Err("no value supplied for hashes".to_string()),
                }
            }
        }
        impl HashList {
            pub fn algorithm<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::HashListAlgorithm>,
                T::Error: ::std::fmt::Display,
            {
                self.algorithm = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for algorithm: {e}")
                    });
                self
            }
            pub fn hashes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.hashes = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for hashes: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<HashList> for super::HashList {
            type Error = super::error::ConversionError;
            fn try_from(
                value: HashList,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    algorithm: value.algorithm?,
                    hashes: value.hashes?,
                })
            }
        }
        impl ::std::convert::From<super::HashList> for HashList {
            fn from(value: super::HashList) -> Self {
                Self {
                    algorithm: Ok(value.algorithm),
                    hashes: Ok(value.hashes),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct InvalidInputError {
            description: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            error: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for InvalidInputError {
            fn default() -> Self {
                Self {
                    description: Err("no value supplied for description".to_string()),
                    error: Err("no value supplied for error".to_string()),
                }
            }
        }
        impl InvalidInputError {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for description: {e}")
                    });
                self
            }
            pub fn error<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.error = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for error: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<InvalidInputError> for super::InvalidInputError {
            type Error = super::error::ConversionError;
            fn try_from(
                value: InvalidInputError,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    error: value.error?,
                })
            }
        }
        impl ::std::convert::From<super::InvalidInputError> for InvalidInputError {
            fn from(value: super::InvalidInputError) -> Self {
                Self {
                    description: Ok(value.description),
                    error: Ok(value.error),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct License {
            body: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for License {
            fn default() -> Self {
                Self {
                    body: Ok(Default::default()),
                    title: Ok(Default::default()),
                }
            }
        }
        impl License {
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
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
        }
        impl ::std::convert::TryFrom<License> for super::License {
            type Error = super::error::ConversionError;
            fn try_from(
                value: License,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    body: value.body?,
                    title: value.title?,
                })
            }
        }
        impl ::std::convert::From<super::License> for License {
            fn from(value: super::License) -> Self {
                Self {
                    body: Ok(value.body),
                    title: Ok(value.title),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct LicenseTag {
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            short: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for LicenseTag {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                    short: Err("no value supplied for short".to_string()),
                }
            }
        }
        impl LicenseTag {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn short<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.short = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for short: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<LicenseTag> for super::LicenseTag {
            type Error = super::error::ConversionError;
            fn try_from(
                value: LicenseTag,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    short: value.short?,
                })
            }
        }
        impl ::std::convert::From<super::LicenseTag> for LicenseTag {
            fn from(value: super::LicenseTag) -> Self {
                Self {
                    name: Ok(value.name),
                    short: Ok(value.short),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct LoaderTag {
            icon: ::std::result::Result<::std::string::String, ::std::string::String>,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            supported_project_types: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for LoaderTag {
            fn default() -> Self {
                Self {
                    icon: Err("no value supplied for icon".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    supported_project_types: Err(
                        "no value supplied for supported_project_types".to_string(),
                    ),
                }
            }
        }
        impl LoaderTag {
            pub fn icon<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.icon = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for icon: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn supported_project_types<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.supported_project_types = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for supported_project_types: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<LoaderTag> for super::LoaderTag {
            type Error = super::error::ConversionError;
            fn try_from(
                value: LoaderTag,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    icon: value.icon?,
                    name: value.name?,
                    supported_project_types: value.supported_project_types?,
                })
            }
        }
        impl ::std::convert::From<super::LoaderTag> for LoaderTag {
            fn from(value: super::LoaderTag) -> Self {
                Self {
                    icon: Ok(value.icon),
                    name: Ok(value.name),
                    supported_project_types: Ok(value.supported_project_types),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ModeratorMessageInner {
            body: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ModeratorMessageInner {
            fn default() -> Self {
                Self {
                    body: Ok(Default::default()),
                    message: Ok(Default::default()),
                }
            }
        }
        impl ModeratorMessageInner {
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for message: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<ModeratorMessageInner>
        for super::ModeratorMessageInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ModeratorMessageInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    body: value.body?,
                    message: value.message?,
                })
            }
        }
        impl ::std::convert::From<super::ModeratorMessageInner>
        for ModeratorMessageInner {
            fn from(value: super::ModeratorMessageInner) -> Self {
                Self {
                    body: Ok(value.body),
                    message: Ok(value.message),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ModifiableProject {
            additional_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            body: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            client_side: ::std::result::Result<
                ::std::option::Option<super::ModifiableProjectClientSide>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            discord_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            donation_urls: ::std::result::Result<
                ::std::vec::Vec<super::ProjectDonationUrl>,
                ::std::string::String,
            >,
            issues_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            license_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            license_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::ModifiableProjectRequestedStatus>,
                ::std::string::String,
            >,
            server_side: ::std::result::Result<
                ::std::option::Option<super::ModifiableProjectServerSide>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            source_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::ModifiableProjectStatus>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            wiki_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ModifiableProject {
            fn default() -> Self {
                Self {
                    additional_categories: Ok(Default::default()),
                    body: Ok(Default::default()),
                    categories: Ok(Default::default()),
                    client_side: Ok(Default::default()),
                    description: Ok(Default::default()),
                    discord_url: Ok(Default::default()),
                    donation_urls: Ok(Default::default()),
                    issues_url: Ok(Default::default()),
                    license_id: Ok(Default::default()),
                    license_url: Ok(Default::default()),
                    requested_status: Ok(Default::default()),
                    server_side: Ok(Default::default()),
                    slug: Ok(Default::default()),
                    source_url: Ok(Default::default()),
                    status: Ok(Default::default()),
                    title: Ok(Default::default()),
                    wiki_url: Ok(Default::default()),
                }
            }
        }
        impl ModifiableProject {
            pub fn additional_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.additional_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for additional_categories: {e}"
                        )
                    });
                self
            }
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.categories = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for categories: {e}")
                    });
                self
            }
            pub fn client_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ModifiableProjectClientSide>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.client_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for client_side: {e}")
                    });
                self
            }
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
            pub fn discord_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.discord_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for discord_url: {e}")
                    });
                self
            }
            pub fn donation_urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ProjectDonationUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.donation_urls = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for donation_urls: {e}")
                    });
                self
            }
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
            pub fn license_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.license_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for license_id: {e}")
                    });
                self
            }
            pub fn license_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.license_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for license_url: {e}")
                    });
                self
            }
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ModifiableProjectRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn server_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ModifiableProjectServerSide>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.server_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for server_side: {e}")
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
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ModifiableProjectStatus>,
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
        impl ::std::convert::TryFrom<ModifiableProject> for super::ModifiableProject {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ModifiableProject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    additional_categories: value.additional_categories?,
                    body: value.body?,
                    categories: value.categories?,
                    client_side: value.client_side?,
                    description: value.description?,
                    discord_url: value.discord_url?,
                    donation_urls: value.donation_urls?,
                    issues_url: value.issues_url?,
                    license_id: value.license_id?,
                    license_url: value.license_url?,
                    requested_status: value.requested_status?,
                    server_side: value.server_side?,
                    slug: value.slug?,
                    source_url: value.source_url?,
                    status: value.status?,
                    title: value.title?,
                    wiki_url: value.wiki_url?,
                })
            }
        }
        impl ::std::convert::From<super::ModifiableProject> for ModifiableProject {
            fn from(value: super::ModifiableProject) -> Self {
                Self {
                    additional_categories: Ok(value.additional_categories),
                    body: Ok(value.body),
                    categories: Ok(value.categories),
                    client_side: Ok(value.client_side),
                    description: Ok(value.description),
                    discord_url: Ok(value.discord_url),
                    donation_urls: Ok(value.donation_urls),
                    issues_url: Ok(value.issues_url),
                    license_id: Ok(value.license_id),
                    license_url: Ok(value.license_url),
                    requested_status: Ok(value.requested_status),
                    server_side: Ok(value.server_side),
                    slug: Ok(value.slug),
                    source_url: Ok(value.source_url),
                    status: Ok(value.status),
                    title: Ok(value.title),
                    wiki_url: Ok(value.wiki_url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ModifyTeamMemberBody {
            ordering: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            payouts_split: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            permissions: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            role: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ModifyTeamMemberBody {
            fn default() -> Self {
                Self {
                    ordering: Ok(Default::default()),
                    payouts_split: Ok(Default::default()),
                    permissions: Ok(Default::default()),
                    role: Ok(Default::default()),
                }
            }
        }
        impl ModifyTeamMemberBody {
            pub fn ordering<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.ordering = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for ordering: {e}")
                    });
                self
            }
            pub fn payouts_split<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.payouts_split = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for payouts_split: {e}")
                    });
                self
            }
            pub fn permissions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.permissions = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for permissions: {e}")
                    });
                self
            }
            pub fn role<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.role = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for role: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<ModifyTeamMemberBody>
        for super::ModifyTeamMemberBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ModifyTeamMemberBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    ordering: value.ordering?,
                    payouts_split: value.payouts_split?,
                    permissions: value.permissions?,
                    role: value.role?,
                })
            }
        }
        impl ::std::convert::From<super::ModifyTeamMemberBody> for ModifyTeamMemberBody {
            fn from(value: super::ModifyTeamMemberBody) -> Self {
                Self {
                    ordering: Ok(value.ordering),
                    payouts_split: Ok(value.payouts_split),
                    permissions: Ok(value.permissions),
                    role: Ok(value.role),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct NonSearchProject {
            additional_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            body: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            client_side: ::std::result::Result<
                ::std::option::Option<super::NonSearchProjectClientSide>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            discord_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            donation_urls: ::std::result::Result<
                ::std::vec::Vec<super::ProjectDonationUrl>,
                ::std::string::String,
            >,
            issues_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::NonSearchProjectRequestedStatus>,
                ::std::string::String,
            >,
            server_side: ::std::result::Result<
                ::std::option::Option<super::NonSearchProjectServerSide>,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            source_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::NonSearchProjectStatus>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            wiki_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for NonSearchProject {
            fn default() -> Self {
                Self {
                    additional_categories: Ok(Default::default()),
                    body: Ok(Default::default()),
                    categories: Ok(Default::default()),
                    client_side: Ok(Default::default()),
                    description: Ok(Default::default()),
                    discord_url: Ok(Default::default()),
                    donation_urls: Ok(Default::default()),
                    issues_url: Ok(Default::default()),
                    requested_status: Ok(Default::default()),
                    server_side: Ok(Default::default()),
                    slug: Ok(Default::default()),
                    source_url: Ok(Default::default()),
                    status: Ok(Default::default()),
                    title: Ok(Default::default()),
                    wiki_url: Ok(Default::default()),
                }
            }
        }
        impl NonSearchProject {
            pub fn additional_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.additional_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for additional_categories: {e}"
                        )
                    });
                self
            }
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.categories = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for categories: {e}")
                    });
                self
            }
            pub fn client_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::NonSearchProjectClientSide>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.client_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for client_side: {e}")
                    });
                self
            }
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
            pub fn discord_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.discord_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for discord_url: {e}")
                    });
                self
            }
            pub fn donation_urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ProjectDonationUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.donation_urls = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for donation_urls: {e}")
                    });
                self
            }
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
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::NonSearchProjectRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn server_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::NonSearchProjectServerSide>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.server_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for server_side: {e}")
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
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::NonSearchProjectStatus>,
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
        impl ::std::convert::TryFrom<NonSearchProject> for super::NonSearchProject {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NonSearchProject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    additional_categories: value.additional_categories?,
                    body: value.body?,
                    categories: value.categories?,
                    client_side: value.client_side?,
                    description: value.description?,
                    discord_url: value.discord_url?,
                    donation_urls: value.donation_urls?,
                    issues_url: value.issues_url?,
                    requested_status: value.requested_status?,
                    server_side: value.server_side?,
                    slug: value.slug?,
                    source_url: value.source_url?,
                    status: value.status?,
                    title: value.title?,
                    wiki_url: value.wiki_url?,
                })
            }
        }
        impl ::std::convert::From<super::NonSearchProject> for NonSearchProject {
            fn from(value: super::NonSearchProject) -> Self {
                Self {
                    additional_categories: Ok(value.additional_categories),
                    body: Ok(value.body),
                    categories: Ok(value.categories),
                    client_side: Ok(value.client_side),
                    description: Ok(value.description),
                    discord_url: Ok(value.discord_url),
                    donation_urls: Ok(value.donation_urls),
                    issues_url: Ok(value.issues_url),
                    requested_status: Ok(value.requested_status),
                    server_side: Ok(value.server_side),
                    slug: Ok(value.slug),
                    source_url: Ok(value.source_url),
                    status: Ok(value.status),
                    title: Ok(value.title),
                    wiki_url: Ok(value.wiki_url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Notification {
            actions: ::std::result::Result<
                ::std::vec::Vec<super::NotificationAction>,
                ::std::string::String,
            >,
            created: ::std::result::Result<::std::string::String, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            link: ::std::result::Result<::std::string::String, ::std::string::String>,
            read: ::std::result::Result<bool, ::std::string::String>,
            text: ::std::result::Result<::std::string::String, ::std::string::String>,
            title: ::std::result::Result<::std::string::String, ::std::string::String>,
            type_: ::std::result::Result<
                ::std::option::Option<super::NotificationType>,
                ::std::string::String,
            >,
            user_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for Notification {
            fn default() -> Self {
                Self {
                    actions: Err("no value supplied for actions".to_string()),
                    created: Err("no value supplied for created".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    link: Err("no value supplied for link".to_string()),
                    read: Err("no value supplied for read".to_string()),
                    text: Err("no value supplied for text".to_string()),
                    title: Err("no value supplied for title".to_string()),
                    type_: Ok(Default::default()),
                    user_id: Err("no value supplied for user_id".to_string()),
                }
            }
        }
        impl Notification {
            pub fn actions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::NotificationAction>>,
                T::Error: ::std::fmt::Display,
            {
                self.actions = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for actions: {e}")
                    });
                self
            }
            pub fn created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.created = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for created: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn link<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.link = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for link: {e}")
                    });
                self
            }
            pub fn read<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.read = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for read: {e}")
                    });
                self
            }
            pub fn text<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.text = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for text: {e}")
                    });
                self
            }
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for title: {e}")
                    });
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::NotificationType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for type_: {e}")
                    });
                self
            }
            pub fn user_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.user_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for user_id: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<Notification> for super::Notification {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Notification,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    actions: value.actions?,
                    created: value.created?,
                    id: value.id?,
                    link: value.link?,
                    read: value.read?,
                    text: value.text?,
                    title: value.title?,
                    type_: value.type_?,
                    user_id: value.user_id?,
                })
            }
        }
        impl ::std::convert::From<super::Notification> for Notification {
            fn from(value: super::Notification) -> Self {
                Self {
                    actions: Ok(value.actions),
                    created: Ok(value.created),
                    id: Ok(value.id),
                    link: Ok(value.link),
                    read: Ok(value.read),
                    text: Ok(value.text),
                    title: Ok(value.title),
                    type_: Ok(value.type_),
                    user_id: Ok(value.user_id),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct NotificationAction {
            action_route: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            title: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for NotificationAction {
            fn default() -> Self {
                Self {
                    action_route: Ok(Default::default()),
                    title: Ok(Default::default()),
                }
            }
        }
        impl NotificationAction {
            pub fn action_route<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.action_route = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for action_route: {e}")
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
        }
        impl ::std::convert::TryFrom<NotificationAction> for super::NotificationAction {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NotificationAction,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action_route: value.action_route?,
                    title: value.title?,
                })
            }
        }
        impl ::std::convert::From<super::NotificationAction> for NotificationAction {
            fn from(value: super::NotificationAction) -> Self {
                Self {
                    action_route: Ok(value.action_route),
                    title: Ok(value.title),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct PatchProjectsBody {
            add_additional_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            add_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            add_donation_urls: ::std::result::Result<
                ::std::vec::Vec<super::ProjectDonationUrl>,
                ::std::string::String,
            >,
            additional_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            discord_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            donation_urls: ::std::result::Result<
                ::std::vec::Vec<super::ProjectDonationUrl>,
                ::std::string::String,
            >,
            issues_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            remove_additional_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            remove_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            remove_donation_urls: ::std::result::Result<
                ::std::vec::Vec<super::ProjectDonationUrl>,
                ::std::string::String,
            >,
            source_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            wiki_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for PatchProjectsBody {
            fn default() -> Self {
                Self {
                    add_additional_categories: Ok(Default::default()),
                    add_categories: Ok(Default::default()),
                    add_donation_urls: Ok(Default::default()),
                    additional_categories: Ok(Default::default()),
                    categories: Ok(Default::default()),
                    discord_url: Ok(Default::default()),
                    donation_urls: Ok(Default::default()),
                    issues_url: Ok(Default::default()),
                    remove_additional_categories: Ok(Default::default()),
                    remove_categories: Ok(Default::default()),
                    remove_donation_urls: Ok(Default::default()),
                    source_url: Ok(Default::default()),
                    wiki_url: Ok(Default::default()),
                }
            }
        }
        impl PatchProjectsBody {
            pub fn add_additional_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.add_additional_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for add_additional_categories: {e}"
                        )
                    });
                self
            }
            pub fn add_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.add_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for add_categories: {e}"
                        )
                    });
                self
            }
            pub fn add_donation_urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ProjectDonationUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.add_donation_urls = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for add_donation_urls: {e}"
                        )
                    });
                self
            }
            pub fn additional_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.additional_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for additional_categories: {e}"
                        )
                    });
                self
            }
            pub fn categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.categories = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for categories: {e}")
                    });
                self
            }
            pub fn discord_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.discord_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for discord_url: {e}")
                    });
                self
            }
            pub fn donation_urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ProjectDonationUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.donation_urls = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for donation_urls: {e}")
                    });
                self
            }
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
            pub fn remove_additional_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.remove_additional_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for remove_additional_categories: {e}"
                        )
                    });
                self
            }
            pub fn remove_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.remove_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for remove_categories: {e}"
                        )
                    });
                self
            }
            pub fn remove_donation_urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ProjectDonationUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.remove_donation_urls = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for remove_donation_urls: {e}"
                        )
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
        impl ::std::convert::TryFrom<PatchProjectsBody> for super::PatchProjectsBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PatchProjectsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    add_additional_categories: value.add_additional_categories?,
                    add_categories: value.add_categories?,
                    add_donation_urls: value.add_donation_urls?,
                    additional_categories: value.additional_categories?,
                    categories: value.categories?,
                    discord_url: value.discord_url?,
                    donation_urls: value.donation_urls?,
                    issues_url: value.issues_url?,
                    remove_additional_categories: value.remove_additional_categories?,
                    remove_categories: value.remove_categories?,
                    remove_donation_urls: value.remove_donation_urls?,
                    source_url: value.source_url?,
                    wiki_url: value.wiki_url?,
                })
            }
        }
        impl ::std::convert::From<super::PatchProjectsBody> for PatchProjectsBody {
            fn from(value: super::PatchProjectsBody) -> Self {
                Self {
                    add_additional_categories: Ok(value.add_additional_categories),
                    add_categories: Ok(value.add_categories),
                    add_donation_urls: Ok(value.add_donation_urls),
                    additional_categories: Ok(value.additional_categories),
                    categories: Ok(value.categories),
                    discord_url: Ok(value.discord_url),
                    donation_urls: Ok(value.donation_urls),
                    issues_url: Ok(value.issues_url),
                    remove_additional_categories: Ok(value.remove_additional_categories),
                    remove_categories: Ok(value.remove_categories),
                    remove_donation_urls: Ok(value.remove_donation_urls),
                    source_url: Ok(value.source_url),
                    wiki_url: Ok(value.wiki_url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Project {
            additional_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            approved: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            body: ::std::result::Result<::std::string::String, ::std::string::String>,
            body_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            client_side: ::std::result::Result<
                super::ProjectClientSide,
                ::std::string::String,
            >,
            color: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            discord_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            donation_urls: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<super::ProjectDonationUrl>>,
                ::std::string::String,
            >,
            downloads: ::std::result::Result<i64, ::std::string::String>,
            environment: ::std::result::Result<
                ::std::vec::Vec<super::EnvironmentEnum>,
                ::std::string::String,
            >,
            followers: ::std::result::Result<i64, ::std::string::String>,
            gallery: ::std::result::Result<
                ::std::vec::Vec<super::GalleryImage>,
                ::std::string::String,
            >,
            game_versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            icon_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            issues_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            license: ::std::result::Result<super::ProjectLicense, ::std::string::String>,
            loaders: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            moderator_message: ::std::result::Result<
                ::std::option::Option<super::ModeratorMessage>,
                ::std::string::String,
            >,
            monetization_status: ::std::result::Result<
                super::ProjectMonetizationStatus,
                ::std::string::String,
            >,
            organization: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            project_type: ::std::result::Result<
                super::ProjectProjectType,
                ::std::string::String,
            >,
            published: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            queued: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            raw_icon_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::ProjectRequestedStatus>,
                ::std::string::String,
            >,
            server_side: ::std::result::Result<
                super::ProjectServerSide,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            source_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<super::ProjectStatus, ::std::string::String>,
            team: ::std::result::Result<::std::string::String, ::std::string::String>,
            thread_id: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            title: ::std::result::Result<::std::string::String, ::std::string::String>,
            updated: ::std::result::Result<::std::string::String, ::std::string::String>,
            versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            wiki_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for Project {
            fn default() -> Self {
                Self {
                    additional_categories: Err(
                        "no value supplied for additional_categories".to_string(),
                    ),
                    approved: Ok(Default::default()),
                    body: Err("no value supplied for body".to_string()),
                    body_url: Ok(Default::default()),
                    categories: Err("no value supplied for categories".to_string()),
                    client_side: Err("no value supplied for client_side".to_string()),
                    color: Ok(Default::default()),
                    description: Err("no value supplied for description".to_string()),
                    discord_url: Ok(Default::default()),
                    donation_urls: Ok(Default::default()),
                    downloads: Err("no value supplied for downloads".to_string()),
                    environment: Err("no value supplied for environment".to_string()),
                    followers: Err("no value supplied for followers".to_string()),
                    gallery: Err("no value supplied for gallery".to_string()),
                    game_versions: Err(
                        "no value supplied for game_versions".to_string(),
                    ),
                    icon_url: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    issues_url: Ok(Default::default()),
                    license: Err("no value supplied for license".to_string()),
                    loaders: Err("no value supplied for loaders".to_string()),
                    moderator_message: Ok(Default::default()),
                    monetization_status: Err(
                        "no value supplied for monetization_status".to_string(),
                    ),
                    organization: Ok(Default::default()),
                    project_type: Err("no value supplied for project_type".to_string()),
                    published: Err("no value supplied for published".to_string()),
                    queued: Ok(Default::default()),
                    raw_icon_url: Ok(Default::default()),
                    requested_status: Ok(Default::default()),
                    server_side: Err("no value supplied for server_side".to_string()),
                    slug: Ok(Default::default()),
                    source_url: Ok(Default::default()),
                    status: Err("no value supplied for status".to_string()),
                    team: Err("no value supplied for team".to_string()),
                    thread_id: Err("no value supplied for thread_id".to_string()),
                    title: Err("no value supplied for title".to_string()),
                    updated: Err("no value supplied for updated".to_string()),
                    versions: Err("no value supplied for versions".to_string()),
                    wiki_url: Ok(Default::default()),
                }
            }
        }
        impl Project {
            pub fn additional_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.additional_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for additional_categories: {e}"
                        )
                    });
                self
            }
            pub fn approved<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.approved = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for approved: {e}")
                    });
                self
            }
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn body_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.body_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body_url: {e}")
                    });
                self
            }
            pub fn categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.categories = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for categories: {e}")
                    });
                self
            }
            pub fn client_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectClientSide>,
                T::Error: ::std::fmt::Display,
            {
                self.client_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for client_side: {e}")
                    });
                self
            }
            pub fn color<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.color = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for color: {e}")
                    });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for description: {e}")
                    });
                self
            }
            pub fn discord_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.discord_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for discord_url: {e}")
                    });
                self
            }
            pub fn donation_urls<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<super::ProjectDonationUrl>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.donation_urls = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for donation_urls: {e}")
                    });
                self
            }
            pub fn downloads<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.downloads = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for downloads: {e}")
                    });
                self
            }
            pub fn environment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::EnvironmentEnum>>,
                T::Error: ::std::fmt::Display,
            {
                self.environment = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for environment: {e}")
                    });
                self
            }
            pub fn followers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.followers = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for followers: {e}")
                    });
                self
            }
            pub fn gallery<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::GalleryImage>>,
                T::Error: ::std::fmt::Display,
            {
                self.gallery = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for gallery: {e}")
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
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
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
            pub fn license<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectLicense>,
                T::Error: ::std::fmt::Display,
            {
                self.license = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for license: {e}")
                    });
                self
            }
            pub fn loaders<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.loaders = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for loaders: {e}")
                    });
                self
            }
            pub fn moderator_message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ModeratorMessage>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.moderator_message = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for moderator_message: {e}"
                        )
                    });
                self
            }
            pub fn monetization_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectMonetizationStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.monetization_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for monetization_status: {e}"
                        )
                    });
                self
            }
            pub fn organization<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.organization = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for organization: {e}")
                    });
                self
            }
            pub fn project_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectProjectType>,
                T::Error: ::std::fmt::Display,
            {
                self.project_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_type: {e}")
                    });
                self
            }
            pub fn published<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.published = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for published: {e}")
                    });
                self
            }
            pub fn queued<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.queued = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for queued: {e}")
                    });
                self
            }
            pub fn raw_icon_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.raw_icon_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for raw_icon_url: {e}")
                    });
                self
            }
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ProjectRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn server_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectServerSide>,
                T::Error: ::std::fmt::Display,
            {
                self.server_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for server_side: {e}")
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
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for status: {e}")
                    });
                self
            }
            pub fn team<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.team = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for team: {e}")
                    });
                self
            }
            pub fn thread_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.thread_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for thread_id: {e}")
                    });
                self
            }
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for title: {e}")
                    });
                self
            }
            pub fn updated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.updated = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for updated: {e}")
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
        impl ::std::convert::TryFrom<Project> for super::Project {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Project,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    additional_categories: value.additional_categories?,
                    approved: value.approved?,
                    body: value.body?,
                    body_url: value.body_url?,
                    categories: value.categories?,
                    client_side: value.client_side?,
                    color: value.color?,
                    description: value.description?,
                    discord_url: value.discord_url?,
                    donation_urls: value.donation_urls?,
                    downloads: value.downloads?,
                    environment: value.environment?,
                    followers: value.followers?,
                    gallery: value.gallery?,
                    game_versions: value.game_versions?,
                    icon_url: value.icon_url?,
                    id: value.id?,
                    issues_url: value.issues_url?,
                    license: value.license?,
                    loaders: value.loaders?,
                    moderator_message: value.moderator_message?,
                    monetization_status: value.monetization_status?,
                    organization: value.organization?,
                    project_type: value.project_type?,
                    published: value.published?,
                    queued: value.queued?,
                    raw_icon_url: value.raw_icon_url?,
                    requested_status: value.requested_status?,
                    server_side: value.server_side?,
                    slug: value.slug?,
                    source_url: value.source_url?,
                    status: value.status?,
                    team: value.team?,
                    thread_id: value.thread_id?,
                    title: value.title?,
                    updated: value.updated?,
                    versions: value.versions?,
                    wiki_url: value.wiki_url?,
                })
            }
        }
        impl ::std::convert::From<super::Project> for Project {
            fn from(value: super::Project) -> Self {
                Self {
                    additional_categories: Ok(value.additional_categories),
                    approved: Ok(value.approved),
                    body: Ok(value.body),
                    body_url: Ok(value.body_url),
                    categories: Ok(value.categories),
                    client_side: Ok(value.client_side),
                    color: Ok(value.color),
                    description: Ok(value.description),
                    discord_url: Ok(value.discord_url),
                    donation_urls: Ok(value.donation_urls),
                    downloads: Ok(value.downloads),
                    environment: Ok(value.environment),
                    followers: Ok(value.followers),
                    gallery: Ok(value.gallery),
                    game_versions: Ok(value.game_versions),
                    icon_url: Ok(value.icon_url),
                    id: Ok(value.id),
                    issues_url: Ok(value.issues_url),
                    license: Ok(value.license),
                    loaders: Ok(value.loaders),
                    moderator_message: Ok(value.moderator_message),
                    monetization_status: Ok(value.monetization_status),
                    organization: Ok(value.organization),
                    project_type: Ok(value.project_type),
                    published: Ok(value.published),
                    queued: Ok(value.queued),
                    raw_icon_url: Ok(value.raw_icon_url),
                    requested_status: Ok(value.requested_status),
                    server_side: Ok(value.server_side),
                    slug: Ok(value.slug),
                    source_url: Ok(value.source_url),
                    status: Ok(value.status),
                    team: Ok(value.team),
                    thread_id: Ok(value.thread_id),
                    title: Ok(value.title),
                    updated: Ok(value.updated),
                    versions: Ok(value.versions),
                    wiki_url: Ok(value.wiki_url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ProjectDependencyList {
            projects: ::std::result::Result<
                ::std::vec::Vec<super::Project>,
                ::std::string::String,
            >,
            versions: ::std::result::Result<
                ::std::vec::Vec<super::Version>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ProjectDependencyList {
            fn default() -> Self {
                Self {
                    projects: Ok(Default::default()),
                    versions: Ok(Default::default()),
                }
            }
        }
        impl ProjectDependencyList {
            pub fn projects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Project>>,
                T::Error: ::std::fmt::Display,
            {
                self.projects = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for projects: {e}")
                    });
                self
            }
            pub fn versions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::Version>>,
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
        impl ::std::convert::TryFrom<ProjectDependencyList>
        for super::ProjectDependencyList {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ProjectDependencyList,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    projects: value.projects?,
                    versions: value.versions?,
                })
            }
        }
        impl ::std::convert::From<super::ProjectDependencyList>
        for ProjectDependencyList {
            fn from(value: super::ProjectDependencyList) -> Self {
                Self {
                    projects: Ok(value.projects),
                    versions: Ok(value.versions),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ProjectDonationUrl {
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            platform: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ProjectDonationUrl {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    platform: Ok(Default::default()),
                    url: Ok(Default::default()),
                }
            }
        }
        impl ProjectDonationUrl {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn platform<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.platform = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for platform: {e}")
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
        impl ::std::convert::TryFrom<ProjectDonationUrl> for super::ProjectDonationUrl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ProjectDonationUrl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    platform: value.platform?,
                    url: value.url?,
                })
            }
        }
        impl ::std::convert::From<super::ProjectDonationUrl> for ProjectDonationUrl {
            fn from(value: super::ProjectDonationUrl) -> Self {
                Self {
                    id: Ok(value.id),
                    platform: Ok(value.platform),
                    url: Ok(value.url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ProjectIdentifier {
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ProjectIdentifier {
            fn default() -> Self {
                Self { id: Ok(Default::default()) }
            }
        }
        impl ProjectIdentifier {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }
        impl ::std::convert::TryFrom<ProjectIdentifier> for super::ProjectIdentifier {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ProjectIdentifier,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }
        impl ::std::convert::From<super::ProjectIdentifier> for ProjectIdentifier {
            fn from(value: super::ProjectIdentifier) -> Self {
                Self { id: Ok(value.id) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ProjectLicense {
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ProjectLicense {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                    url: Ok(Default::default()),
                }
            }
        }
        impl ProjectLicense {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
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
        impl ::std::convert::TryFrom<ProjectLicense> for super::ProjectLicense {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ProjectLicense,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                    url: value.url?,
                })
            }
        }
        impl ::std::convert::From<super::ProjectLicense> for ProjectLicense {
            fn from(value: super::ProjectLicense) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                    url: Ok(value.url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ProjectResult {
            all_project_types: ::std::result::Result<
                ::std::vec::Vec<super::ProjectResultAllProjectTypesItem>,
                ::std::string::String,
            >,
            author: ::std::result::Result<::std::string::String, ::std::string::String>,
            author_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            client_side: ::std::result::Result<
                super::ProjectResultClientSide,
                ::std::string::String,
            >,
            color: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            date_created: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            date_modified: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            disclosure_types: ::std::result::Result<
                ::std::vec::Vec<super::DisclosureTypeEnum>,
                ::std::string::String,
            >,
            display_categories: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            downloads: ::std::result::Result<i64, ::std::string::String>,
            environment: ::std::result::Result<
                ::std::vec::Vec<super::EnvironmentEnum>,
                ::std::string::String,
            >,
            featured_gallery: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            follows: ::std::result::Result<i64, ::std::string::String>,
            gallery: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            icon_url: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            latest_version: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            license: ::std::result::Result<::std::string::String, ::std::string::String>,
            organization: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            organization_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            project_id: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            project_type: ::std::result::Result<
                super::ProjectResultProjectType,
                ::std::string::String,
            >,
            server_side: ::std::result::Result<
                super::ProjectResultServerSide,
                ::std::string::String,
            >,
            slug: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            title: ::std::result::Result<::std::string::String, ::std::string::String>,
            versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ProjectResult {
            fn default() -> Self {
                Self {
                    all_project_types: Err(
                        "no value supplied for all_project_types".to_string(),
                    ),
                    author: Err("no value supplied for author".to_string()),
                    author_id: Ok(Default::default()),
                    categories: Err("no value supplied for categories".to_string()),
                    client_side: Err("no value supplied for client_side".to_string()),
                    color: Ok(Default::default()),
                    date_created: Err("no value supplied for date_created".to_string()),
                    date_modified: Err(
                        "no value supplied for date_modified".to_string(),
                    ),
                    description: Err("no value supplied for description".to_string()),
                    disclosure_types: Err(
                        "no value supplied for disclosure_types".to_string(),
                    ),
                    display_categories: Err(
                        "no value supplied for display_categories".to_string(),
                    ),
                    downloads: Err("no value supplied for downloads".to_string()),
                    environment: Err("no value supplied for environment".to_string()),
                    featured_gallery: Ok(Default::default()),
                    follows: Err("no value supplied for follows".to_string()),
                    gallery: Err("no value supplied for gallery".to_string()),
                    icon_url: Err("no value supplied for icon_url".to_string()),
                    latest_version: Err(
                        "no value supplied for latest_version".to_string(),
                    ),
                    license: Err("no value supplied for license".to_string()),
                    organization: Ok(Default::default()),
                    organization_id: Ok(Default::default()),
                    project_id: Err("no value supplied for project_id".to_string()),
                    project_type: Err("no value supplied for project_type".to_string()),
                    server_side: Err("no value supplied for server_side".to_string()),
                    slug: Ok(Default::default()),
                    title: Err("no value supplied for title".to_string()),
                    versions: Err("no value supplied for versions".to_string()),
                }
            }
        }
        impl ProjectResult {
            pub fn all_project_types<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ProjectResultAllProjectTypesItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.all_project_types = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for all_project_types: {e}"
                        )
                    });
                self
            }
            pub fn author<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.author = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for author: {e}")
                    });
                self
            }
            pub fn author_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.author_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for author_id: {e}")
                    });
                self
            }
            pub fn categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.categories = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for categories: {e}")
                    });
                self
            }
            pub fn client_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectResultClientSide>,
                T::Error: ::std::fmt::Display,
            {
                self.client_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for client_side: {e}")
                    });
                self
            }
            pub fn color<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.color = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for color: {e}")
                    });
                self
            }
            pub fn date_created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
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
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.date_modified = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for date_modified: {e}")
                    });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for description: {e}")
                    });
                self
            }
            pub fn disclosure_types<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::DisclosureTypeEnum>>,
                T::Error: ::std::fmt::Display,
            {
                self.disclosure_types = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for disclosure_types: {e}"
                        )
                    });
                self
            }
            pub fn display_categories<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.display_categories = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for display_categories: {e}"
                        )
                    });
                self
            }
            pub fn downloads<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.downloads = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for downloads: {e}")
                    });
                self
            }
            pub fn environment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::EnvironmentEnum>>,
                T::Error: ::std::fmt::Display,
            {
                self.environment = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for environment: {e}")
                    });
                self
            }
            pub fn featured_gallery<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.featured_gallery = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for featured_gallery: {e}"
                        )
                    });
                self
            }
            pub fn follows<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.follows = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for follows: {e}")
                    });
                self
            }
            pub fn gallery<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.gallery = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for gallery: {e}")
                    });
                self
            }
            pub fn icon_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.icon_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for icon_url: {e}")
                    });
                self
            }
            pub fn latest_version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.latest_version = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for latest_version: {e}"
                        )
                    });
                self
            }
            pub fn license<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.license = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for license: {e}")
                    });
                self
            }
            pub fn organization<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.organization = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for organization: {e}")
                    });
                self
            }
            pub fn organization_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.organization_id = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for organization_id: {e}"
                        )
                    });
                self
            }
            pub fn project_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.project_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_id: {e}")
                    });
                self
            }
            pub fn project_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectResultProjectType>,
                T::Error: ::std::fmt::Display,
            {
                self.project_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_type: {e}")
                    });
                self
            }
            pub fn server_side<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ProjectResultServerSide>,
                T::Error: ::std::fmt::Display,
            {
                self.server_side = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for server_side: {e}")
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
            pub fn title<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.title = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for title: {e}")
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
        impl ::std::convert::TryFrom<ProjectResult> for super::ProjectResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ProjectResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    all_project_types: value.all_project_types?,
                    author: value.author?,
                    author_id: value.author_id?,
                    categories: value.categories?,
                    client_side: value.client_side?,
                    color: value.color?,
                    date_created: value.date_created?,
                    date_modified: value.date_modified?,
                    description: value.description?,
                    disclosure_types: value.disclosure_types?,
                    display_categories: value.display_categories?,
                    downloads: value.downloads?,
                    environment: value.environment?,
                    featured_gallery: value.featured_gallery?,
                    follows: value.follows?,
                    gallery: value.gallery?,
                    icon_url: value.icon_url?,
                    latest_version: value.latest_version?,
                    license: value.license?,
                    organization: value.organization?,
                    organization_id: value.organization_id?,
                    project_id: value.project_id?,
                    project_type: value.project_type?,
                    server_side: value.server_side?,
                    slug: value.slug?,
                    title: value.title?,
                    versions: value.versions?,
                })
            }
        }
        impl ::std::convert::From<super::ProjectResult> for ProjectResult {
            fn from(value: super::ProjectResult) -> Self {
                Self {
                    all_project_types: Ok(value.all_project_types),
                    author: Ok(value.author),
                    author_id: Ok(value.author_id),
                    categories: Ok(value.categories),
                    client_side: Ok(value.client_side),
                    color: Ok(value.color),
                    date_created: Ok(value.date_created),
                    date_modified: Ok(value.date_modified),
                    description: Ok(value.description),
                    disclosure_types: Ok(value.disclosure_types),
                    display_categories: Ok(value.display_categories),
                    downloads: Ok(value.downloads),
                    environment: Ok(value.environment),
                    featured_gallery: Ok(value.featured_gallery),
                    follows: Ok(value.follows),
                    gallery: Ok(value.gallery),
                    icon_url: Ok(value.icon_url),
                    latest_version: Ok(value.latest_version),
                    license: Ok(value.license),
                    organization: Ok(value.organization),
                    organization_id: Ok(value.organization_id),
                    project_id: Ok(value.project_id),
                    project_type: Ok(value.project_type),
                    server_side: Ok(value.server_side),
                    slug: Ok(value.slug),
                    title: Ok(value.title),
                    versions: Ok(value.versions),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Report {
            body: ::std::result::Result<::std::string::String, ::std::string::String>,
            closed: ::std::result::Result<bool, ::std::string::String>,
            created: ::std::result::Result<::std::string::String, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            item_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            item_type: ::std::result::Result<
                super::ReportItemType,
                ::std::string::String,
            >,
            report_type: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            reporter: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            thread_id: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for Report {
            fn default() -> Self {
                Self {
                    body: Err("no value supplied for body".to_string()),
                    closed: Err("no value supplied for closed".to_string()),
                    created: Err("no value supplied for created".to_string()),
                    id: Ok(Default::default()),
                    item_id: Err("no value supplied for item_id".to_string()),
                    item_type: Err("no value supplied for item_type".to_string()),
                    report_type: Err("no value supplied for report_type".to_string()),
                    reporter: Err("no value supplied for reporter".to_string()),
                    thread_id: Err("no value supplied for thread_id".to_string()),
                }
            }
        }
        impl Report {
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn closed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.closed = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for closed: {e}")
                    });
                self
            }
            pub fn created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.created = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for created: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn item_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.item_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for item_id: {e}")
                    });
                self
            }
            pub fn item_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ReportItemType>,
                T::Error: ::std::fmt::Display,
            {
                self.item_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for item_type: {e}")
                    });
                self
            }
            pub fn report_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.report_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for report_type: {e}")
                    });
                self
            }
            pub fn reporter<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.reporter = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for reporter: {e}")
                    });
                self
            }
            pub fn thread_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.thread_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for thread_id: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<Report> for super::Report {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Report,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    body: value.body?,
                    closed: value.closed?,
                    created: value.created?,
                    id: value.id?,
                    item_id: value.item_id?,
                    item_type: value.item_type?,
                    report_type: value.report_type?,
                    reporter: value.reporter?,
                    thread_id: value.thread_id?,
                })
            }
        }
        impl ::std::convert::From<super::Report> for Report {
            fn from(value: super::Report) -> Self {
                Self {
                    body: Ok(value.body),
                    closed: Ok(value.closed),
                    created: Ok(value.created),
                    id: Ok(value.id),
                    item_id: Ok(value.item_id),
                    item_type: Ok(value.item_type),
                    report_type: Ok(value.report_type),
                    reporter: Ok(value.reporter),
                    thread_id: Ok(value.thread_id),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Schedule {
            requested_status: ::std::result::Result<
                super::ScheduleRequestedStatus,
                ::std::string::String,
            >,
            time: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for Schedule {
            fn default() -> Self {
                Self {
                    requested_status: Err(
                        "no value supplied for requested_status".to_string(),
                    ),
                    time: Err("no value supplied for time".to_string()),
                }
            }
        }
        impl Schedule {
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ScheduleRequestedStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.time = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for time: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<Schedule> for super::Schedule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Schedule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    requested_status: value.requested_status?,
                    time: value.time?,
                })
            }
        }
        impl ::std::convert::From<super::Schedule> for Schedule {
            fn from(value: super::Schedule) -> Self {
                Self {
                    requested_status: Ok(value.requested_status),
                    time: Ok(value.time),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct SearchResults {
            hits: ::std::result::Result<
                ::std::vec::Vec<super::ProjectResult>,
                ::std::string::String,
            >,
            limit: ::std::result::Result<i64, ::std::string::String>,
            offset: ::std::result::Result<i64, ::std::string::String>,
            total_hits: ::std::result::Result<i64, ::std::string::String>,
        }
        impl ::std::default::Default for SearchResults {
            fn default() -> Self {
                Self {
                    hits: Err("no value supplied for hits".to_string()),
                    limit: Err("no value supplied for limit".to_string()),
                    offset: Err("no value supplied for offset".to_string()),
                    total_hits: Err("no value supplied for total_hits".to_string()),
                }
            }
        }
        impl SearchResults {
            pub fn hits<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ProjectResult>>,
                T::Error: ::std::fmt::Display,
            {
                self.hits = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for hits: {e}")
                    });
                self
            }
            pub fn limit<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.limit = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for limit: {e}")
                    });
                self
            }
            pub fn offset<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.offset = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for offset: {e}")
                    });
                self
            }
            pub fn total_hits<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.total_hits = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for total_hits: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<SearchResults> for super::SearchResults {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SearchResults,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    hits: value.hits?,
                    limit: value.limit?,
                    offset: value.offset?,
                    total_hits: value.total_hits?,
                })
            }
        }
        impl ::std::convert::From<super::SearchResults> for SearchResults {
            fn from(value: super::SearchResults) -> Self {
                Self {
                    hits: Ok(value.hits),
                    limit: Ok(value.limit),
                    offset: Ok(value.offset),
                    total_hits: Ok(value.total_hits),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Statistics {
            authors: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            files: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            projects: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            versions: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for Statistics {
            fn default() -> Self {
                Self {
                    authors: Ok(Default::default()),
                    files: Ok(Default::default()),
                    projects: Ok(Default::default()),
                    versions: Ok(Default::default()),
                }
            }
        }
        impl Statistics {
            pub fn authors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.authors = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for authors: {e}")
                    });
                self
            }
            pub fn files<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.files = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for files: {e}")
                    });
                self
            }
            pub fn projects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.projects = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for projects: {e}")
                    });
                self
            }
            pub fn versions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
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
        impl ::std::convert::TryFrom<Statistics> for super::Statistics {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Statistics,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    authors: value.authors?,
                    files: value.files?,
                    projects: value.projects?,
                    versions: value.versions?,
                })
            }
        }
        impl ::std::convert::From<super::Statistics> for Statistics {
            fn from(value: super::Statistics) -> Self {
                Self {
                    authors: Ok(value.authors),
                    files: Ok(value.files),
                    projects: Ok(value.projects),
                    versions: Ok(value.versions),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct TeamMember {
            accepted: ::std::result::Result<bool, ::std::string::String>,
            ordering: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            payouts_split: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            permissions: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            role: ::std::result::Result<::std::string::String, ::std::string::String>,
            team_id: ::std::result::Result<::std::string::String, ::std::string::String>,
            user: ::std::result::Result<super::User, ::std::string::String>,
        }
        impl ::std::default::Default for TeamMember {
            fn default() -> Self {
                Self {
                    accepted: Err("no value supplied for accepted".to_string()),
                    ordering: Ok(Default::default()),
                    payouts_split: Ok(Default::default()),
                    permissions: Ok(Default::default()),
                    role: Err("no value supplied for role".to_string()),
                    team_id: Err("no value supplied for team_id".to_string()),
                    user: Err("no value supplied for user".to_string()),
                }
            }
        }
        impl TeamMember {
            pub fn accepted<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.accepted = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for accepted: {e}")
                    });
                self
            }
            pub fn ordering<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.ordering = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for ordering: {e}")
                    });
                self
            }
            pub fn payouts_split<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.payouts_split = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for payouts_split: {e}")
                    });
                self
            }
            pub fn permissions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.permissions = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for permissions: {e}")
                    });
                self
            }
            pub fn role<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.role = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for role: {e}")
                    });
                self
            }
            pub fn team_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.team_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for team_id: {e}")
                    });
                self
            }
            pub fn user<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::User>,
                T::Error: ::std::fmt::Display,
            {
                self.user = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for user: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<TeamMember> for super::TeamMember {
            type Error = super::error::ConversionError;
            fn try_from(
                value: TeamMember,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    accepted: value.accepted?,
                    ordering: value.ordering?,
                    payouts_split: value.payouts_split?,
                    permissions: value.permissions?,
                    role: value.role?,
                    team_id: value.team_id?,
                    user: value.user?,
                })
            }
        }
        impl ::std::convert::From<super::TeamMember> for TeamMember {
            fn from(value: super::TeamMember) -> Self {
                Self {
                    accepted: Ok(value.accepted),
                    ordering: Ok(value.ordering),
                    payouts_split: Ok(value.payouts_split),
                    permissions: Ok(value.permissions),
                    role: Ok(value.role),
                    team_id: Ok(value.team_id),
                    user: Ok(value.user),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Thread {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            members: ::std::result::Result<
                ::std::vec::Vec<super::User>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::ThreadMessage>,
                ::std::string::String,
            >,
            project_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            report_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<super::ThreadType, ::std::string::String>,
        }
        impl ::std::default::Default for Thread {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    members: Err("no value supplied for members".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    project_id: Ok(Default::default()),
                    report_id: Ok(Default::default()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }
        impl Thread {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn members<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::User>>,
                T::Error: ::std::fmt::Display,
            {
                self.members = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for members: {e}")
                    });
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::ThreadMessage>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for messages: {e}")
                    });
                self
            }
            pub fn project_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.project_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_id: {e}")
                    });
                self
            }
            pub fn report_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.report_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for report_id: {e}")
                    });
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ThreadType>,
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
        impl ::std::convert::TryFrom<Thread> for super::Thread {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Thread,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    members: value.members?,
                    messages: value.messages?,
                    project_id: value.project_id?,
                    report_id: value.report_id?,
                    type_: value.type_?,
                })
            }
        }
        impl ::std::convert::From<super::Thread> for Thread {
            fn from(value: super::Thread) -> Self {
                Self {
                    id: Ok(value.id),
                    members: Ok(value.members),
                    messages: Ok(value.messages),
                    project_id: Ok(value.project_id),
                    report_id: Ok(value.report_id),
                    type_: Ok(value.type_),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ThreadMessage {
            author_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            body: ::std::result::Result<super::ThreadMessageBody, ::std::string::String>,
            created: ::std::result::Result<::std::string::String, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for ThreadMessage {
            fn default() -> Self {
                Self {
                    author_id: Ok(Default::default()),
                    body: Err("no value supplied for body".to_string()),
                    created: Err("no value supplied for created".to_string()),
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }
        impl ThreadMessage {
            pub fn author_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.author_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for author_id: {e}")
                    });
                self
            }
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ThreadMessageBody>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.created = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for created: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }
        impl ::std::convert::TryFrom<ThreadMessage> for super::ThreadMessage {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ThreadMessage,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    author_id: value.author_id?,
                    body: value.body?,
                    created: value.created?,
                    id: value.id?,
                })
            }
        }
        impl ::std::convert::From<super::ThreadMessage> for ThreadMessage {
            fn from(value: super::ThreadMessage) -> Self {
                Self {
                    author_id: Ok(value.author_id),
                    body: Ok(value.body),
                    created: Ok(value.created),
                    id: Ok(value.id),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct ThreadMessageBody {
            body: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            new_status: ::std::result::Result<
                ::std::option::Option<super::ThreadMessageBodyNewStatus>,
                ::std::string::String,
            >,
            old_status: ::std::result::Result<
                ::std::option::Option<super::ThreadMessageBodyOldStatus>,
                ::std::string::String,
            >,
            private: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            replying_to: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                super::ThreadMessageBodyType,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for ThreadMessageBody {
            fn default() -> Self {
                Self {
                    body: Ok(Default::default()),
                    new_status: Ok(Default::default()),
                    old_status: Ok(Default::default()),
                    private: Ok(Default::default()),
                    replying_to: Ok(Default::default()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }
        impl ThreadMessageBody {
            pub fn body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.body = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for body: {e}")
                    });
                self
            }
            pub fn new_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ThreadMessageBodyNewStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.new_status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for new_status: {e}")
                    });
                self
            }
            pub fn old_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ThreadMessageBodyOldStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.old_status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for old_status: {e}")
                    });
                self
            }
            pub fn private<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.private = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for private: {e}")
                    });
                self
            }
            pub fn replying_to<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.replying_to = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for replying_to: {e}")
                    });
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ThreadMessageBodyType>,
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
        impl ::std::convert::TryFrom<ThreadMessageBody> for super::ThreadMessageBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ThreadMessageBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    body: value.body?,
                    new_status: value.new_status?,
                    old_status: value.old_status?,
                    private: value.private?,
                    replying_to: value.replying_to?,
                    type_: value.type_?,
                })
            }
        }
        impl ::std::convert::From<super::ThreadMessageBody> for ThreadMessageBody {
            fn from(value: super::ThreadMessageBody) -> Self {
                Self {
                    body: Ok(value.body),
                    new_status: Ok(value.new_status),
                    old_status: Ok(value.old_status),
                    private: Ok(value.private),
                    replying_to: Ok(value.replying_to),
                    type_: Ok(value.type_),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct User {
            auth_providers: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                ::std::string::String,
            >,
            avatar_url: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            badges: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            bio: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            created: ::std::result::Result<::std::string::String, ::std::string::String>,
            email: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            email_verified: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            github_id: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            has_password: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            has_totp: ::std::result::Result<
                ::std::option::Option<bool>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            payout_data: ::std::result::Result<
                ::std::option::Option<super::UserPayoutData>,
                ::std::string::String,
            >,
            role: ::std::result::Result<super::UserRole, ::std::string::String>,
            username: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for User {
            fn default() -> Self {
                Self {
                    auth_providers: Ok(Default::default()),
                    avatar_url: Err("no value supplied for avatar_url".to_string()),
                    badges: Ok(Default::default()),
                    bio: Ok(Default::default()),
                    created: Err("no value supplied for created".to_string()),
                    email: Ok(Default::default()),
                    email_verified: Ok(Default::default()),
                    github_id: Ok(Default::default()),
                    has_password: Ok(Default::default()),
                    has_totp: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    name: Ok(Default::default()),
                    payout_data: Ok(Default::default()),
                    role: Err("no value supplied for role".to_string()),
                    username: Err("no value supplied for username".to_string()),
                }
            }
        }
        impl User {
            pub fn auth_providers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.auth_providers = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for auth_providers: {e}"
                        )
                    });
                self
            }
            pub fn avatar_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.avatar_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for avatar_url: {e}")
                    });
                self
            }
            pub fn badges<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.badges = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for badges: {e}")
                    });
                self
            }
            pub fn bio<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.bio = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for bio: {e}")
                    });
                self
            }
            pub fn created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.created = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for created: {e}")
                    });
                self
            }
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for email: {e}")
                    });
                self
            }
            pub fn email_verified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.email_verified = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for email_verified: {e}"
                        )
                    });
                self
            }
            pub fn github_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.github_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for github_id: {e}")
                    });
                self
            }
            pub fn has_password<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.has_password = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for has_password: {e}")
                    });
                self
            }
            pub fn has_totp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.has_totp = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for has_totp: {e}")
                    });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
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
            pub fn payout_data<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::UserPayoutData>>,
                T::Error: ::std::fmt::Display,
            {
                self.payout_data = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for payout_data: {e}")
                    });
                self
            }
            pub fn role<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::UserRole>,
                T::Error: ::std::fmt::Display,
            {
                self.role = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for role: {e}")
                    });
                self
            }
            pub fn username<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.username = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for username: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<User> for super::User {
            type Error = super::error::ConversionError;
            fn try_from(
                value: User,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    auth_providers: value.auth_providers?,
                    avatar_url: value.avatar_url?,
                    badges: value.badges?,
                    bio: value.bio?,
                    created: value.created?,
                    email: value.email?,
                    email_verified: value.email_verified?,
                    github_id: value.github_id?,
                    has_password: value.has_password?,
                    has_totp: value.has_totp?,
                    id: value.id?,
                    name: value.name?,
                    payout_data: value.payout_data?,
                    role: value.role?,
                    username: value.username?,
                })
            }
        }
        impl ::std::convert::From<super::User> for User {
            fn from(value: super::User) -> Self {
                Self {
                    auth_providers: Ok(value.auth_providers),
                    avatar_url: Ok(value.avatar_url),
                    badges: Ok(value.badges),
                    bio: Ok(value.bio),
                    created: Ok(value.created),
                    email: Ok(value.email),
                    email_verified: Ok(value.email_verified),
                    github_id: Ok(value.github_id),
                    has_password: Ok(value.has_password),
                    has_totp: Ok(value.has_totp),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    payout_data: Ok(value.payout_data),
                    role: Ok(value.role),
                    username: Ok(value.username),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct UserIdentifier {
            user_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for UserIdentifier {
            fn default() -> Self {
                Self {
                    user_id: Err("no value supplied for user_id".to_string()),
                }
            }
        }
        impl UserIdentifier {
            pub fn user_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.user_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for user_id: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<UserIdentifier> for super::UserIdentifier {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserIdentifier,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { user_id: value.user_id? })
            }
        }
        impl ::std::convert::From<super::UserIdentifier> for UserIdentifier {
            fn from(value: super::UserIdentifier) -> Self {
                Self { user_id: Ok(value.user_id) }
            }
        }
        #[derive(Clone, Debug)]
        pub struct UserPayoutDataInner {
            balance: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            payout_address: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            payout_wallet: ::std::result::Result<
                ::std::option::Option<super::UserPayoutDataInnerPayoutWallet>,
                ::std::string::String,
            >,
            payout_wallet_type: ::std::result::Result<
                ::std::option::Option<super::UserPayoutDataInnerPayoutWalletType>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for UserPayoutDataInner {
            fn default() -> Self {
                Self {
                    balance: Ok(Default::default()),
                    payout_address: Ok(Default::default()),
                    payout_wallet: Ok(Default::default()),
                    payout_wallet_type: Ok(Default::default()),
                }
            }
        }
        impl UserPayoutDataInner {
            pub fn balance<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.balance = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for balance: {e}")
                    });
                self
            }
            pub fn payout_address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.payout_address = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for payout_address: {e}"
                        )
                    });
                self
            }
            pub fn payout_wallet<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UserPayoutDataInnerPayoutWallet>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.payout_wallet = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for payout_wallet: {e}")
                    });
                self
            }
            pub fn payout_wallet_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UserPayoutDataInnerPayoutWalletType>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.payout_wallet_type = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for payout_wallet_type: {e}"
                        )
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<UserPayoutDataInner>
        for super::UserPayoutDataInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserPayoutDataInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    balance: value.balance?,
                    payout_address: value.payout_address?,
                    payout_wallet: value.payout_wallet?,
                    payout_wallet_type: value.payout_wallet_type?,
                })
            }
        }
        impl ::std::convert::From<super::UserPayoutDataInner> for UserPayoutDataInner {
            fn from(value: super::UserPayoutDataInner) -> Self {
                Self {
                    balance: Ok(value.balance),
                    payout_address: Ok(value.payout_address),
                    payout_wallet: Ok(value.payout_wallet),
                    payout_wallet_type: Ok(value.payout_wallet_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct UserPayoutHistory {
            all_time: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            last_month: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            payouts: ::std::result::Result<
                ::std::vec::Vec<super::UserPayoutHistoryEntry>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for UserPayoutHistory {
            fn default() -> Self {
                Self {
                    all_time: Ok(Default::default()),
                    last_month: Ok(Default::default()),
                    payouts: Ok(Default::default()),
                }
            }
        }
        impl UserPayoutHistory {
            pub fn all_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.all_time = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for all_time: {e}")
                    });
                self
            }
            pub fn last_month<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_month = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for last_month: {e}")
                    });
                self
            }
            pub fn payouts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::UserPayoutHistoryEntry>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.payouts = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for payouts: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<UserPayoutHistory> for super::UserPayoutHistory {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserPayoutHistory,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    all_time: value.all_time?,
                    last_month: value.last_month?,
                    payouts: value.payouts?,
                })
            }
        }
        impl ::std::convert::From<super::UserPayoutHistory> for UserPayoutHistory {
            fn from(value: super::UserPayoutHistory) -> Self {
                Self {
                    all_time: Ok(value.all_time),
                    last_month: Ok(value.last_month),
                    payouts: Ok(value.payouts),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct UserPayoutHistoryEntry {
            amount: ::std::result::Result<
                ::std::option::Option<i64>,
                ::std::string::String,
            >,
            created: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for UserPayoutHistoryEntry {
            fn default() -> Self {
                Self {
                    amount: Ok(Default::default()),
                    created: Ok(Default::default()),
                    status: Ok(Default::default()),
                }
            }
        }
        impl UserPayoutHistoryEntry {
            pub fn amount<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.amount = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for amount: {e}")
                    });
                self
            }
            pub fn created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.created = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for created: {e}")
                    });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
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
        impl ::std::convert::TryFrom<UserPayoutHistoryEntry>
        for super::UserPayoutHistoryEntry {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UserPayoutHistoryEntry,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    amount: value.amount?,
                    created: value.created?,
                    status: value.status?,
                })
            }
        }
        impl ::std::convert::From<super::UserPayoutHistoryEntry>
        for UserPayoutHistoryEntry {
            fn from(value: super::UserPayoutHistoryEntry) -> Self {
                Self {
                    amount: Ok(value.amount),
                    created: Ok(value.created),
                    status: Ok(value.status),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct Version {
            author_id: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            changelog: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            changelog_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            date_published: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            dependencies: ::std::result::Result<
                ::std::vec::Vec<super::VersionDependency>,
                ::std::string::String,
            >,
            downloads: ::std::result::Result<i64, ::std::string::String>,
            environment: ::std::result::Result<
                super::EnvironmentEnum,
                ::std::string::String,
            >,
            featured: ::std::result::Result<bool, ::std::string::String>,
            files: ::std::result::Result<
                ::std::vec::Vec<super::VersionFile>,
                ::std::string::String,
            >,
            game_versions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            loaders: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::std::string::String, ::std::string::String>,
            project_id: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            requested_status: ::std::result::Result<
                ::std::option::Option<super::VersionRequestedStatus>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::VersionStatus>,
                ::std::string::String,
            >,
            version_number: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            version_type: ::std::result::Result<
                super::VersionVersionType,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for Version {
            fn default() -> Self {
                Self {
                    author_id: Err("no value supplied for author_id".to_string()),
                    changelog: Ok(Default::default()),
                    changelog_url: Ok(Default::default()),
                    date_published: Err(
                        "no value supplied for date_published".to_string(),
                    ),
                    dependencies: Ok(Default::default()),
                    downloads: Err("no value supplied for downloads".to_string()),
                    environment: Err("no value supplied for environment".to_string()),
                    featured: Err("no value supplied for featured".to_string()),
                    files: Err("no value supplied for files".to_string()),
                    game_versions: Err(
                        "no value supplied for game_versions".to_string(),
                    ),
                    id: Err("no value supplied for id".to_string()),
                    loaders: Err("no value supplied for loaders".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    project_id: Err("no value supplied for project_id".to_string()),
                    requested_status: Ok(Default::default()),
                    status: Ok(Default::default()),
                    version_number: Err(
                        "no value supplied for version_number".to_string(),
                    ),
                    version_type: Err("no value supplied for version_type".to_string()),
                }
            }
        }
        impl Version {
            pub fn author_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.author_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for author_id: {e}")
                    });
                self
            }
            pub fn changelog<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.changelog = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for changelog: {e}")
                    });
                self
            }
            pub fn changelog_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.changelog_url = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for changelog_url: {e}")
                    });
                self
            }
            pub fn date_published<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.date_published = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for date_published: {e}"
                        )
                    });
                self
            }
            pub fn dependencies<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VersionDependency>>,
                T::Error: ::std::fmt::Display,
            {
                self.dependencies = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for dependencies: {e}")
                    });
                self
            }
            pub fn downloads<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.downloads = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for downloads: {e}")
                    });
                self
            }
            pub fn environment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::EnvironmentEnum>,
                T::Error: ::std::fmt::Display,
            {
                self.environment = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for environment: {e}")
                    });
                self
            }
            pub fn featured<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.featured = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for featured: {e}")
                    });
                self
            }
            pub fn files<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::VersionFile>>,
                T::Error: ::std::fmt::Display,
            {
                self.files = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for files: {e}")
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
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn loaders<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.loaders = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for loaders: {e}")
                    });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for name: {e}")
                    });
                self
            }
            pub fn project_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.project_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_id: {e}")
                    });
                self
            }
            pub fn requested_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::VersionRequestedStatus>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.requested_status = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for requested_status: {e}"
                        )
                    });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::VersionStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for status: {e}")
                    });
                self
            }
            pub fn version_number<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.version_number = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for version_number: {e}"
                        )
                    });
                self
            }
            pub fn version_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VersionVersionType>,
                T::Error: ::std::fmt::Display,
            {
                self.version_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_type: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<Version> for super::Version {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Version,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    author_id: value.author_id?,
                    changelog: value.changelog?,
                    changelog_url: value.changelog_url?,
                    date_published: value.date_published?,
                    dependencies: value.dependencies?,
                    downloads: value.downloads?,
                    environment: value.environment?,
                    featured: value.featured?,
                    files: value.files?,
                    game_versions: value.game_versions?,
                    id: value.id?,
                    loaders: value.loaders?,
                    name: value.name?,
                    project_id: value.project_id?,
                    requested_status: value.requested_status?,
                    status: value.status?,
                    version_number: value.version_number?,
                    version_type: value.version_type?,
                })
            }
        }
        impl ::std::convert::From<super::Version> for Version {
            fn from(value: super::Version) -> Self {
                Self {
                    author_id: Ok(value.author_id),
                    changelog: Ok(value.changelog),
                    changelog_url: Ok(value.changelog_url),
                    date_published: Ok(value.date_published),
                    dependencies: Ok(value.dependencies),
                    downloads: Ok(value.downloads),
                    environment: Ok(value.environment),
                    featured: Ok(value.featured),
                    files: Ok(value.files),
                    game_versions: Ok(value.game_versions),
                    id: Ok(value.id),
                    loaders: Ok(value.loaders),
                    name: Ok(value.name),
                    project_id: Ok(value.project_id),
                    requested_status: Ok(value.requested_status),
                    status: Ok(value.status),
                    version_number: Ok(value.version_number),
                    version_type: Ok(value.version_type),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct VersionDependency {
            dependency_type: ::std::result::Result<
                super::VersionDependencyDependencyType,
                ::std::string::String,
            >,
            file_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            project_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            version_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for VersionDependency {
            fn default() -> Self {
                Self {
                    dependency_type: Err(
                        "no value supplied for dependency_type".to_string(),
                    ),
                    file_name: Ok(Default::default()),
                    project_id: Ok(Default::default()),
                    version_id: Ok(Default::default()),
                }
            }
        }
        impl VersionDependency {
            pub fn dependency_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VersionDependencyDependencyType>,
                T::Error: ::std::fmt::Display,
            {
                self.dependency_type = value
                    .try_into()
                    .map_err(|e| {
                        format!(
                            "error converting supplied value for dependency_type: {e}"
                        )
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
            pub fn project_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.project_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for project_id: {e}")
                    });
                self
            }
            pub fn version_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.version_id = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for version_id: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<VersionDependency> for super::VersionDependency {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VersionDependency,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    dependency_type: value.dependency_type?,
                    file_name: value.file_name?,
                    project_id: value.project_id?,
                    version_id: value.version_id?,
                })
            }
        }
        impl ::std::convert::From<super::VersionDependency> for VersionDependency {
            fn from(value: super::VersionDependency) -> Self {
                Self {
                    dependency_type: Ok(value.dependency_type),
                    file_name: Ok(value.file_name),
                    project_id: Ok(value.project_id),
                    version_id: Ok(value.version_id),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct VersionFile {
            file_type: ::std::result::Result<
                ::std::option::Option<super::FileTypeEnum>,
                ::std::string::String,
            >,
            filename: ::std::result::Result<
                ::std::string::String,
                ::std::string::String,
            >,
            hashes: ::std::result::Result<
                super::VersionFileHashes,
                ::std::string::String,
            >,
            primary: ::std::result::Result<bool, ::std::string::String>,
            size: ::std::result::Result<i64, ::std::string::String>,
            url: ::std::result::Result<::std::string::String, ::std::string::String>,
        }
        impl ::std::default::Default for VersionFile {
            fn default() -> Self {
                Self {
                    file_type: Ok(Default::default()),
                    filename: Err("no value supplied for filename".to_string()),
                    hashes: Err("no value supplied for hashes".to_string()),
                    primary: Err("no value supplied for primary".to_string()),
                    size: Err("no value supplied for size".to_string()),
                    url: Err("no value supplied for url".to_string()),
                }
            }
        }
        impl VersionFile {
            pub fn file_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::FileTypeEnum>>,
                T::Error: ::std::fmt::Display,
            {
                self.file_type = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for file_type: {e}")
                    });
                self
            }
            pub fn filename<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.filename = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for filename: {e}")
                    });
                self
            }
            pub fn hashes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::VersionFileHashes>,
                T::Error: ::std::fmt::Display,
            {
                self.hashes = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for hashes: {e}")
                    });
                self
            }
            pub fn primary<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.primary = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for primary: {e}")
                    });
                self
            }
            pub fn size<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.size = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for size: {e}")
                    });
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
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
        impl ::std::convert::TryFrom<VersionFile> for super::VersionFile {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VersionFile,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    file_type: value.file_type?,
                    filename: value.filename?,
                    hashes: value.hashes?,
                    primary: value.primary?,
                    size: value.size?,
                    url: value.url?,
                })
            }
        }
        impl ::std::convert::From<super::VersionFile> for VersionFile {
            fn from(value: super::VersionFile) -> Self {
                Self {
                    file_type: Ok(value.file_type),
                    filename: Ok(value.filename),
                    hashes: Ok(value.hashes),
                    primary: Ok(value.primary),
                    size: Ok(value.size),
                    url: Ok(value.url),
                }
            }
        }
        #[derive(Clone, Debug)]
        pub struct VersionFileHashes {
            sha1: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            sha512: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }
        impl ::std::default::Default for VersionFileHashes {
            fn default() -> Self {
                Self {
                    sha1: Ok(Default::default()),
                    sha512: Ok(Default::default()),
                }
            }
        }
        impl VersionFileHashes {
            pub fn sha1<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.sha1 = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for sha1: {e}")
                    });
                self
            }
            pub fn sha512<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.sha512 = value
                    .try_into()
                    .map_err(|e| {
                        format!("error converting supplied value for sha512: {e}")
                    });
                self
            }
        }
        impl ::std::convert::TryFrom<VersionFileHashes> for super::VersionFileHashes {
            type Error = super::error::ConversionError;
            fn try_from(
                value: VersionFileHashes,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    sha1: value.sha1?,
                    sha512: value.sha512?,
                })
            }
        }
        impl ::std::convert::From<super::VersionFileHashes> for VersionFileHashes {
            fn from(value: super::VersionFileHashes) -> Self {
                Self {
                    sha1: Ok(value.sha1),
                    sha512: Ok(value.sha512),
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
/**Client for Labrinth

This documentation doesn't provide a way to test our API. In order to facilitate testing, we recommend the following tools:

- [cURL](https://curl.se/) (recommended, command-line)
- [ReqBIN](https://reqbin.com/) (recommended, online)
- [Postman](https://www.postman.com/downloads/)
- [Insomnia](https://insomnia.rest/)
- Your web browser, if you don't need to send headers or a request body

Once you have a working client, you can test that it works by making a `GET` request to `https://staging-api.modrinth.com/`:

```json
{
  "about": "Welcome traveler!",
  "documentation": "https://docs.modrinth.com",
  "name": "modrinth-labrinth",
  "version": "2.7.0"
}
```

If you got a response similar to the one above, you can use the Modrinth API!
When you want to go live using the production API, use `api.modrinth.com` instead of `staging-api.modrinth.com`.

## Authentication
This API has two options for authentication: personal access tokens and [OAuth2](https://en.wikipedia.org/wiki/OAuth).
All tokens are tied to a Modrinth user and use the `Authorization` header of the request.

Example:
```
Authorization: mrp_RNtLRSPmGj2pd1v1ubi52nX7TJJM9sznrmwhAuj511oe4t1jAqAQ3D6Wc8Ic
```

You do not need a token for most requests. Generally speaking, only the following types of requests require a token:
- those which create data (such as version creation)
- those which modify data (such as editing a project)
- those which access private data (such as draft projects, notifications, emails, and payout data)

Each request requiring authentication has a certain scope. For example, to view the email of the user being requested, the token must have the `USER_READ_EMAIL` scope.
You can find the list of available scopes [on GitHub](https://github.com/modrinth/labrinth/blob/master/src/models/pats.rs#L15). Making a request with an invalid scope will return a 401 error.

Please note that certain scopes and requests cannot be completed with a personal access token or using OAuth.
For example, deleting a user account can only be done through Modrinth's frontend.

A detailed guide on OAuth has been published in [Modrinth's technical documentation](https://docs.modrinth.com/guide/oauth).

### Personal access tokens
Personal access tokens (PATs) can be generated in from [the user settings](https://modrinth.com/settings/account).

### GitHub tokens
For backwards compatibility purposes, some types of GitHub tokens also work for authenticating a user with Modrinth's API, granting all scopes.
**We urge any application still using GitHub tokens to start using personal access tokens for security and reliability purposes.**
GitHub tokens will cease to function to authenticate with Modrinth's API as soon as version 3 of the API is made generally available.

## Cross-Origin Resource Sharing
This API features Cross-Origin Resource Sharing (CORS) implemented in compliance with the [W3C spec](https://www.w3.org/TR/cors/).
This allows for cross-domain communication from the browser.
All responses have a wildcard same-origin which makes them completely public and accessible to everyone, including any code on any site.

## Identifiers
The majority of items you can interact with in the API have a unique eight-digit base62 ID.
Projects, versions, users, threads, teams, and reports all use this same way of identifying themselves.
Version files use the sha1 or sha512 file hashes as identifiers.

Each project and user has a friendlier way of identifying them; slugs and usernames, respectively.
While unique IDs are constant, slugs and usernames can change at any moment.
If you want to store something in the long term, it is recommended to use the unique ID.

## Ratelimits
The API has a ratelimit defined per IP. Limits and remaining amounts are given in the response headers.
- `X-Ratelimit-Limit`: the maximum number of requests that can be made in a minute
- `X-Ratelimit-Remaining`: the number of requests remaining in the current ratelimit window
- `X-Ratelimit-Reset`: the time in seconds until the ratelimit window resets

Ratelimits are the same no matter whether you use a token or not.
The ratelimit is currently 300 requests per minute. If you have a use case requiring a higher limit, please [contact us](mailto:support@modrinth.com).

## User Agents
To access the Modrinth API, you **must** use provide a uniquely-identifying `User-Agent` header.
Providing a user agent that only identifies your HTTP client library (such as "okhttp/4.9.3") increases the likelihood that we will block your traffic.
It is recommended, but not required, to include contact information in your user agent.
This allows us to contact you if we would like a change in your application's behavior without having to block your traffic.
- Bad: `User-Agent: okhttp/4.9.3`
- Good: `User-Agent: project_name`
- Better: `User-Agent: github_username/project_name/1.56.0`
- Best: `User-Agent: github_username/project_name/1.56.0 (launcher.com)` or `User-Agent: github_username/project_name/1.56.0 (contact@launcher.com)`

## Versioning
Modrinth follows a simple pattern for its API versioning.
In the event of a breaking API change, the API version in the URL path is bumped, and migration steps will be published below.

When an API is no longer the current one, it will immediately be considered deprecated.
No more support will be provided for API versions older than the current one.
It will be kept for some time, but this amount of time is not certain.

We will exercise various tactics to get people to update their implementation of our API.
One example is by adding something like `STOP USING THIS API` to various data returned by the API.

Once an API version is completely deprecated, it will permanently return a 410 error.
Please ensure your application handles these 410 errors.

### Migrations
Inside the following spoiler, you will be able to find all changes between versions of the Modrinth API, accompanied by tips and a guide to migrate applications to newer versions.

Here, you can also find changes for [Minotaur](https://github.com/modrinth/minotaur), Modrinth's official Gradle plugin. Major versions of Minotaur directly correspond to major versions of the Modrinth API.

<details><summary>API v1 to API v2</summary>

These bullet points cover most changes in the v2 API, but please note that fields containing `mod` in most contexts have been shifted to `project`.  For example, in the search route, the field `mod_id` was renamed to `project_id`.

- The search route has been moved from `/api/v1/mod` to `/v2/search`
- New project fields: `project_type` (may be `mod` or `modpack`), `moderation_message` (which has a `message` and `body`), `gallery`
- New search facet: `project_type`
- Alphabetical sort removed (it didn't work and is not possible due to limits in MeiliSearch)
- New search fields: `project_type`, `gallery`
  - The gallery field is an array of URLs to images that are part of the project's gallery
- The gallery is a new feature which allows the user to upload images showcasing their mod to the CDN which will be displayed on their mod page
- Internal change: Any project file uploaded to Modrinth is now validated to make sure it's a valid Minecraft mod, Modpack, etc.
  - For example, a Forge 1.17 mod with a JAR not containing a mods.toml will not be allowed to be uploaded to Modrinth
- In project creation, projects may not upload a mod with no versions to review, however they can be saved as a draft
  - Similarly, for version creation, a version may not be uploaded without any files
- Donation URLs have been enabled
- New project status: `archived`. Projects with this status do not appear in search
- Tags (such as categories, loaders) now have icons (SVGs) and specific project types attached
- Dependencies have been wiped and replaced with a new system
- Notifications now have a `type` field, such as `project_update`

Along with this, project subroutes (such as `/v2/project/{id}/version`) now allow the slug to be used as the ID. This is also the case with user routes.

</details><details><summary>Minotaur v1 to Minotaur v2</summary>

Minotaur 2.x introduced a few breaking changes to how your buildscript is formatted.

First, instead of registering your own `publishModrinth` task, Minotaur now automatically creates a `modrinth` task. As such, you can replace the `task publishModrinth(type: TaskModrinthUpload) {` line with just `modrinth {`.

To declare supported Minecraft versions and mod loaders, the `gameVersions` and `loaders` arrays must now be used. The syntax for these are pretty self-explanatory.

Instead of using `releaseType`, you must now use `versionType`. This was actually changed in v1.2.0, but very few buildscripts have moved on from v1.1.0.

Dependencies have been changed to a special DSL. Create a `dependencies` block within the `modrinth` block, and then use `scope.type("project/version")`. For example, `required.project("fabric-api")` adds a required project dependency on Fabric API.

You may now use the slug anywhere that a project ID was previously required.

</details>


https://modrinth.com/legal/terms

Version: v2.7.0/366f528*/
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
        "v2.7.0/366f528"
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
    /**Search projects

Sends a `GET` request to `/search`

Arguments:
- `facets`: Facets are an essential concept for understanding how to filter out results.

These are the most commonly used facet types:
- `project_type`
- `all_project_types` (matches against every project type across all of the project's versions, not just the primary/version-specific type)
- `categories` (loaders are lumped in with categories in search)
- `versions`
- `open_source`
- `environment` (one of the following values)
  - `client_and_server`
  - `client_only`
  - `client_only_server_optional`
  - `singleplayer_only`
  - `server_only`
  - `server_only_client_optional`
  - `dedicated_server_only`
  - `client_or_server`
  - `client_or_server_prefers_both`
  - `unknown`
- `disclosure_types` (list of any of the following values)
  - `ai_content`
  - `ai_content_code`
  - `ai_content_assets`
  - `ai_content_text`
  - `ai_functionality`
  - `advertisements`
  - `epilepsy_triggers`
  - `system_interactions`
  - `telemetry`
  - `telemetry_opt_in`
  - `telemetry_opt_out`
  - `telemetry_always_active`
  - `derivative_work`
  - `paid_features`
  - `archived`
- `client_side` (deprecated - use `environment` instead)
- `server_side` (deprecated - use `environment` instead)

Several others are also available for use, though these should not be used outside very specific use cases.
- `title`
- `author`
- `follows`
- `project_id`
- `license`
- `downloads`
- `created_timestamp` (uses Unix timestamp)
- `modified_timestamp` (uses Unix timestamp)

In order to then use these facets, you need a value to filter by, as well as an operation to perform on this value.
The most common operation is `:` (same as `=`), though you can also use `!=`, `>=`, `>`, `<=`, and `<`.
Join together the type, operation, and value, and you've got your string.
```
{type} {operation} {value}
```

Examples:
```
categories = adventure
versions != 1.20.1
downloads <= 100
```

You then join these strings together in arrays to signal `AND` and `OR` operators.

##### OR
All elements in a single array are considered to be joined by OR statements.
For example, the search `[["versions:1.16.5", "versions:1.17.1"]]` translates to `Projects that support 1.16.5 OR 1.17.1`.

##### AND
Separate arrays are considered to be joined by AND statements.
For example, the search `[["versions:1.16.5"], ["project_type:modpack"]]` translates to `Projects that support 1.16.5 AND are modpacks`.

- `index`: The sorting method used for sorting search results
- `limit`: The number of results returned by the search
- `offset`: The offset into the search. Skips this number of results
- `query`: The query to search for
```ignore
let response = client.search_projects()
    .facets(facets)
    .index(index)
    .limit(limit)
    .offset(offset)
    .query(query)
    .send()
    .await;
```*/
    pub fn search_projects(&self) -> builder::SearchProjects<'_> {
        builder::SearchProjects::new(self)
    }
    /**Get a project

Sends a `GET` request to `/project/{id|slug}`

Arguments:
- `id_slug`: The ID or slug of the project
```ignore
let response = client.get_project()
    .id_slug(id_slug)
    .send()
    .await;
```*/
    pub fn get_project(&self) -> builder::GetProject<'_> {
        builder::GetProject::new(self)
    }
    /**Get multiple projects

Sends a `GET` request to `/projects`

Arguments:
- `ids`: The IDs and/or slugs of the projects
```ignore
let response = client.get_projects()
    .ids(ids)
    .send()
    .await;
```*/
    pub fn get_projects(&self) -> builder::GetProjects<'_> {
        builder::GetProjects::new(self)
    }
    /**Get a list of random projects

Sends a `GET` request to `/projects_random`

Arguments:
- `count`: The number of random projects to return
```ignore
let response = client.random_projects()
    .count(count)
    .send()
    .await;
```*/
    pub fn random_projects(&self) -> builder::RandomProjects<'_> {
        builder::RandomProjects::new(self)
    }
    /**Check project slug/ID validity

Sends a `GET` request to `/project/{id|slug}/check`

Arguments:
- `id_slug`: The ID or slug of the project
```ignore
let response = client.check_project_validity()
    .id_slug(id_slug)
    .send()
    .await;
```*/
    pub fn check_project_validity(&self) -> builder::CheckProjectValidity<'_> {
        builder::CheckProjectValidity::new(self)
    }
    /**Get all of a project's dependencies

Sends a `GET` request to `/project/{id|slug}/dependencies`

Arguments:
- `id_slug`: The ID or slug of the project
```ignore
let response = client.get_dependencies()
    .id_slug(id_slug)
    .send()
    .await;
```*/
    pub fn get_dependencies(&self) -> builder::GetDependencies<'_> {
        builder::GetDependencies::new(self)
    }
    /**List project's versions

Sends a `GET` request to `/project/{id|slug}/version`

Arguments:
- `id_slug`: The ID or slug of the project
- `featured`: Allows to filter for featured or non-featured versions only
- `game_versions`: The game versions to filter for
- `include_changelog`: Allows you to toggle the inclusion of the changelog field in the response. It is highly recommended to use include_changelog=false in most cases unless you specifically need the changelog for all versions.
- `loaders`: The types of loaders to filter for
```ignore
let response = client.get_project_versions()
    .id_slug(id_slug)
    .featured(featured)
    .game_versions(game_versions)
    .include_changelog(include_changelog)
    .loaders(loaders)
    .send()
    .await;
```*/
    pub fn get_project_versions(&self) -> builder::GetProjectVersions<'_> {
        builder::GetProjectVersions::new(self)
    }
    /**Get a version

Sends a `GET` request to `/version/{id}`

Arguments:
- `id`: The ID of the version
```ignore
let response = client.get_version()
    .id(id)
    .send()
    .await;
```*/
    pub fn get_version(&self) -> builder::GetVersion<'_> {
        builder::GetVersion::new(self)
    }
    /**Get a version given a version number or ID

Please note that, if the version number provided matches multiple versions, only the **oldest matching version** will be returned.

Sends a `GET` request to `/project/{id|slug}/version/{id|number}`

Arguments:
- `id_slug`: The ID or slug of the project
- `id_number`: The version ID or version number
```ignore
let response = client.get_version_from_id_or_number()
    .id_slug(id_slug)
    .id_number(id_number)
    .send()
    .await;
```*/
    pub fn get_version_from_id_or_number(
        &self,
    ) -> builder::GetVersionFromIdOrNumber<'_> {
        builder::GetVersionFromIdOrNumber::new(self)
    }
    /**Get multiple versions

Sends a `GET` request to `/versions`

Arguments:
- `ids`: The IDs of the versions
```ignore
let response = client.get_versions()
    .ids(ids)
    .send()
    .await;
```*/
    pub fn get_versions(&self) -> builder::GetVersions<'_> {
        builder::GetVersions::new(self)
    }
    /**Get version from hash

Sends a `GET` request to `/version_file/{hash}`

Arguments:
- `hash`: The hash of the file, considering its byte content, and encoded in hexadecimal
- `algorithm`: The algorithm of the hash
- `multiple`: Whether to return multiple results when looking for this hash
```ignore
let response = client.version_from_hash()
    .hash(hash)
    .algorithm(algorithm)
    .multiple(multiple)
    .send()
    .await;
```*/
    pub fn version_from_hash(&self) -> builder::VersionFromHash<'_> {
        builder::VersionFromHash::new(self)
    }
    /**Latest version of a project from a hash, loader(s), and game version(s)

Sends a `POST` request to `/version_file/{hash}/update`

Arguments:
- `hash`: The hash of the file, considering its byte content, and encoded in hexadecimal
- `algorithm`: The algorithm of the hash
- `body`: Parameters of the updated version requested
```ignore
let response = client.get_latest_version_from_hash()
    .hash(hash)
    .algorithm(algorithm)
    .body(body)
    .send()
    .await;
```*/
    pub fn get_latest_version_from_hash(&self) -> builder::GetLatestVersionFromHash<'_> {
        builder::GetLatestVersionFromHash::new(self)
    }
    /**Get versions from hashes

This is the same as [`/version_file/{hash}`](#operation/versionFromHash) except it accepts multiple hashes.

Sends a `POST` request to `/version_files`

Arguments:
- `body`: Hashes and algorithm of the versions requested
```ignore
let response = client.versions_from_hashes()
    .body(body)
    .send()
    .await;
```*/
    pub fn versions_from_hashes(&self) -> builder::VersionsFromHashes<'_> {
        builder::VersionsFromHashes::new(self)
    }
    /**Latest versions of multiple projects from hashes, loader(s), and game version(s)

This is the same as [`/version_file/{hash}/update`](#operation/getLatestVersionFromHash) except it accepts multiple hashes.

Sends a `POST` request to `/version_files/update`

Arguments:
- `body`: Parameters of the updated version requested
```ignore
let response = client.get_latest_versions_from_hashes()
    .body(body)
    .send()
    .await;
```*/
    pub fn get_latest_versions_from_hashes(
        &self,
    ) -> builder::GetLatestVersionsFromHashes<'_> {
        builder::GetLatestVersionsFromHashes::new(self)
    }
    /**Get a user

Sends a `GET` request to `/user/{id|username}`

Arguments:
- `id_username`: The ID or username of the user
```ignore
let response = client.get_user()
    .id_username(id_username)
    .send()
    .await;
```*/
    pub fn get_user(&self) -> builder::GetUser<'_> {
        builder::GetUser::new(self)
    }
    /**Get user from authorization header

Sends a `GET` request to `/user`

```ignore
let response = client.get_user_from_auth()
    .send()
    .await;
```*/
    pub fn get_user_from_auth(&self) -> builder::GetUserFromAuth<'_> {
        builder::GetUserFromAuth::new(self)
    }
    /**Get multiple users

Sends a `GET` request to `/users`

Arguments:
- `ids`: The IDs of the users
```ignore
let response = client.get_users()
    .ids(ids)
    .send()
    .await;
```*/
    pub fn get_users(&self) -> builder::GetUsers<'_> {
        builder::GetUsers::new(self)
    }
    /**Get user's projects

Sends a `GET` request to `/user/{id|username}/projects`

Arguments:
- `id_username`: The ID or username of the user
```ignore
let response = client.get_user_projects()
    .id_username(id_username)
    .send()
    .await;
```*/
    pub fn get_user_projects(&self) -> builder::GetUserProjects<'_> {
        builder::GetUserProjects::new(self)
    }
    /**Get a thread

Sends a `GET` request to `/thread/{id}`

Arguments:
- `id`: The ID of the thread
```ignore
let response = client.get_thread()
    .id(id)
    .send()
    .await;
```*/
    pub fn get_thread(&self) -> builder::GetThread<'_> {
        builder::GetThread::new(self)
    }
    /**Get multiple threads

Sends a `GET` request to `/threads`

Arguments:
- `ids`: The IDs of the threads
```ignore
let response = client.get_threads()
    .ids(ids)
    .send()
    .await;
```*/
    pub fn get_threads(&self) -> builder::GetThreads<'_> {
        builder::GetThreads::new(self)
    }
    /**Get a project's team members

Sends a `GET` request to `/project/{id|slug}/members`

Arguments:
- `id_slug`: The ID or slug of the project
```ignore
let response = client.get_project_team_members()
    .id_slug(id_slug)
    .send()
    .await;
```*/
    pub fn get_project_team_members(&self) -> builder::GetProjectTeamMembers<'_> {
        builder::GetProjectTeamMembers::new(self)
    }
    /**Get a team's members

Sends a `GET` request to `/team/{id}/members`

Arguments:
- `id`: The ID of the team
```ignore
let response = client.get_team_members()
    .id(id)
    .send()
    .await;
```*/
    pub fn get_team_members(&self) -> builder::GetTeamMembers<'_> {
        builder::GetTeamMembers::new(self)
    }
    /**Get the members of multiple teams

Sends a `GET` request to `/teams`

Arguments:
- `ids`: The IDs of the teams
```ignore
let response = client.get_teams()
    .ids(ids)
    .send()
    .await;
```*/
    pub fn get_teams(&self) -> builder::GetTeams<'_> {
        builder::GetTeams::new(self)
    }
    /**Get a list of categories

Gets an array of categories, their icons, and applicable project types

Sends a `GET` request to `/tag/category`

```ignore
let response = client.category_list()
    .send()
    .await;
```*/
    pub fn category_list(&self) -> builder::CategoryList<'_> {
        builder::CategoryList::new(self)
    }
    /**Get a list of loaders

Gets an array of loaders, their icons, and supported project types

Sends a `GET` request to `/tag/loader`

```ignore
let response = client.loader_list()
    .send()
    .await;
```*/
    pub fn loader_list(&self) -> builder::LoaderList<'_> {
        builder::LoaderList::new(self)
    }
    /**Get a list of game versions

Gets an array of game versions and information about them

Sends a `GET` request to `/tag/game_version`

```ignore
let response = client.version_list()
    .send()
    .await;
```*/
    pub fn version_list(&self) -> builder::VersionList<'_> {
        builder::VersionList::new(self)
    }
    /**Get a list of licenses

Deprecated - simply use SPDX IDs.

Sends a `GET` request to `/tag/license`

```ignore
let response = client.license_list()
    .send()
    .await;
```*/
    pub fn license_list(&self) -> builder::LicenseList<'_> {
        builder::LicenseList::new(self)
    }
    /**Get the text and title of a license

Sends a `GET` request to `/tag/license/{id}`

Arguments:
- `id`: The license ID to get the text of
```ignore
let response = client.license_text()
    .id(id)
    .send()
    .await;
```*/
    pub fn license_text(&self) -> builder::LicenseText<'_> {
        builder::LicenseText::new(self)
    }
    /**Get a list of donation platforms

Gets an array of donation platforms and information about them

Sends a `GET` request to `/tag/donation_platform`

```ignore
let response = client.donation_platform_list()
    .send()
    .await;
```*/
    pub fn donation_platform_list(&self) -> builder::DonationPlatformList<'_> {
        builder::DonationPlatformList::new(self)
    }
    /**Get a list of report types

Gets an array of valid report types

Sends a `GET` request to `/tag/report_type`

```ignore
let response = client.report_type_list()
    .send()
    .await;
```*/
    pub fn report_type_list(&self) -> builder::ReportTypeList<'_> {
        builder::ReportTypeList::new(self)
    }
    /**Get a list of project types

Gets an array of valid project types

Sends a `GET` request to `/tag/project_type`

```ignore
let response = client.project_type_list()
    .send()
    .await;
```*/
    pub fn project_type_list(&self) -> builder::ProjectTypeList<'_> {
        builder::ProjectTypeList::new(self)
    }
    /**Get a list of side types

Gets an array of valid side types

Sends a `GET` request to `/tag/side_type`

```ignore
let response = client.side_type_list()
    .send()
    .await;
```*/
    pub fn side_type_list(&self) -> builder::SideTypeList<'_> {
        builder::SideTypeList::new(self)
    }
    /**Forge Updates JSON file

If you're a Forge mod developer, your Modrinth mods have an automatically generated `updates.json` using the
[Forge Update Checker](https://docs.minecraftforge.net/en/latest/misc/updatechecker/).

The only setup is to insert the URL into the `[[mods]]` section of your `mods.toml` file as such:

```toml
[[mods]]
# the other stuff here - ID, version, display name, etc.
updateJSONURL = "https://api.modrinth.com/updates/{slug|ID}/forge_updates.json"
```

Replace `{slug|id}` with the slug or ID of your project.

Modrinth will handle the rest! When you update your mod, Forge will notify your users that their copy of your mod is out of date.

Make sure that the version format you use for your Modrinth releases is the same as the version format you use in your `mods.toml`.
If you use a format such as `1.2.3-forge` or `1.2.3+1.19` with your Modrinth releases but your `mods.toml` only has `1.2.3`,
the update checker may not function properly.

If you're using NeoForge, NeoForge versions will, by default, not appear in the default URL.
You will need to add `?neoforge=only` to show your NeoForge-only versions, or `?neoforge=include` for both.

```toml
[[mods]]
# the other stuff here - ID, version, display name, etc.
updateJSONURL = "https://api.modrinth.com/updates/{slug|ID}/forge_updates.json?neoforge=only"
```


Sends a `GET` request to `/updates/{id|slug}/forge_updates.json`

Arguments:
- `id_slug`: The ID or slug of the project
- `neoforge`: Whether to include NeoForge versions. Can be `only` (NeoForge-only versions), `include` (both Forge and NeoForge versions), or omitted (Forge-only versions).
```ignore
let response = client.forge_updates()
    .id_slug(id_slug)
    .neoforge(neoforge)
    .send()
    .await;
```*/
    pub fn forge_updates(&self) -> builder::ForgeUpdates<'_> {
        builder::ForgeUpdates::new(self)
    }
    /**Various statistics about this Modrinth instance

Sends a `GET` request to `/statistics`

```ignore
let response = client.statistics()
    .send()
    .await;
```*/
    pub fn statistics(&self) -> builder::Statistics<'_> {
        builder::Statistics::new(self)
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
    /**Builder for [`Client::search_projects`]

[`Client::search_projects`]: super::Client::search_projects*/
    #[derive(Debug, Clone)]
    pub struct SearchProjects<'a> {
        client: &'a super::Client,
        facets: Result<Option<::std::string::String>, String>,
        index: Result<Option<types::SearchProjectsIndex>, String>,
        limit: Result<Option<i64>, String>,
        offset: Result<Option<i64>, String>,
        query: Result<Option<::std::string::String>, String>,
    }
    impl<'a> SearchProjects<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                facets: Ok(None),
                index: Ok(None),
                limit: Ok(None),
                offset: Ok(None),
                query: Ok(None),
            }
        }
        pub fn facets<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.facets = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for facets failed"
                        .to_string()
                });
            self
        }
        pub fn index<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SearchProjectsIndex>,
        {
            self.index = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `SearchProjectsIndex` for index failed".to_string()
                });
            self
        }
        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.limit = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i64` for limit failed".to_string());
            self
        }
        pub fn offset<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.offset = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i64` for offset failed".to_string());
            self
        }
        pub fn query<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.query = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for query failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/search`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<types::SearchResults>,
            Error<types::InvalidInputError>,
        > {
            let Self { client, facets, index, limit, offset, query } = self;
            let facets = facets.map_err(Error::InvalidRequest)?;
            let index = index.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let query = query.map_err(Error::InvalidRequest)?;
            let url = format!("{}/search", client.baseurl,);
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
                .query(&QueryParam::new("facets", &facets))
                .query(&QueryParam::new("index", &index))
                .query(&QueryParam::new("limit", &limit))
                .query(&QueryParam::new("offset", &offset))
                .query(&QueryParam::new("query", &query))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "search_projects",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                400u16 => {
                    Err(
                        Error::ErrorResponse(
                            ResponseValue::from_response(response).await?,
                        ),
                    )
                }
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_project`]

[`Client::get_project`]: super::Client::get_project*/
    #[derive(Debug, Clone)]
    pub struct GetProject<'a> {
        client: &'a super::Client,
        id_slug: Result<::std::string::String, String>,
    }
    impl<'a> GetProject<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_slug: Err("id_slug was not initialized".to_string()),
            }
        }
        pub fn id_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_slug = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_slug failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/project/{id|slug}`
        pub async fn send(self) -> Result<ResponseValue<types::Project>, Error<()>> {
            let Self { client, id_slug } = self;
            let id_slug = id_slug.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/project/{}", client.baseurl, encode_path(& id_slug.to_string()),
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
                operation_id: "get_project",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_projects`]

[`Client::get_projects`]: super::Client::get_projects*/
    #[derive(Debug, Clone)]
    pub struct GetProjects<'a> {
        client: &'a super::Client,
        ids: Result<::std::string::String, String>,
    }
    impl<'a> GetProjects<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                ids: Err("ids was not initialized".to_string()),
            }
        }
        pub fn ids<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ids = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for ids failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/projects`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::Project>>, Error<()>> {
            let Self { client, ids } = self;
            let ids = ids.map_err(Error::InvalidRequest)?;
            let url = format!("{}/projects", client.baseurl,);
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
                .query(&QueryParam::new("ids", &ids))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_projects",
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
    /**Builder for [`Client::random_projects`]

[`Client::random_projects`]: super::Client::random_projects*/
    #[derive(Debug, Clone)]
    pub struct RandomProjects<'a> {
        client: &'a super::Client,
        count: Result<i64, String>,
    }
    impl<'a> RandomProjects<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                count: Err("count was not initialized".to_string()),
            }
        }
        pub fn count<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.count = value
                .try_into()
                .map_err(|_| "conversion to `i64` for count failed".to_string());
            self
        }
        ///Sends a `GET` request to `/projects_random`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::std::vec::Vec<types::Project>>,
            Error<types::InvalidInputError>,
        > {
            let Self { client, count } = self;
            let count = count.map_err(Error::InvalidRequest)?;
            let url = format!("{}/projects_random", client.baseurl,);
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
                .query(&QueryParam::new("count", &count))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "random_projects",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                400u16 => {
                    Err(
                        Error::ErrorResponse(
                            ResponseValue::from_response(response).await?,
                        ),
                    )
                }
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::check_project_validity`]

[`Client::check_project_validity`]: super::Client::check_project_validity*/
    #[derive(Debug, Clone)]
    pub struct CheckProjectValidity<'a> {
        client: &'a super::Client,
        id_slug: Result<::std::string::String, String>,
    }
    impl<'a> CheckProjectValidity<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_slug: Err("id_slug was not initialized".to_string()),
            }
        }
        pub fn id_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_slug = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_slug failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/project/{id|slug}/check`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::ProjectIdentifier>, Error<()>> {
            let Self { client, id_slug } = self;
            let id_slug = id_slug.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/project/{}/check", client.baseurl, encode_path(& id_slug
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
                operation_id: "check_project_validity",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_dependencies`]

[`Client::get_dependencies`]: super::Client::get_dependencies*/
    #[derive(Debug, Clone)]
    pub struct GetDependencies<'a> {
        client: &'a super::Client,
        id_slug: Result<::std::string::String, String>,
    }
    impl<'a> GetDependencies<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_slug: Err("id_slug was not initialized".to_string()),
            }
        }
        pub fn id_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_slug = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_slug failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/project/{id|slug}/dependencies`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::ProjectDependencyList>, Error<()>> {
            let Self { client, id_slug } = self;
            let id_slug = id_slug.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/project/{}/dependencies", client.baseurl, encode_path(& id_slug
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
                operation_id: "get_dependencies",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_project_versions`]

[`Client::get_project_versions`]: super::Client::get_project_versions*/
    #[derive(Debug, Clone)]
    pub struct GetProjectVersions<'a> {
        client: &'a super::Client,
        id_slug: Result<::std::string::String, String>,
        featured: Result<Option<bool>, String>,
        game_versions: Result<Option<::std::string::String>, String>,
        include_changelog: Result<Option<bool>, String>,
        loaders: Result<Option<::std::string::String>, String>,
    }
    impl<'a> GetProjectVersions<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_slug: Err("id_slug was not initialized".to_string()),
                featured: Ok(None),
                game_versions: Ok(None),
                include_changelog: Ok(None),
                loaders: Ok(None),
            }
        }
        pub fn id_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_slug = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_slug failed"
                        .to_string()
                });
            self
        }
        pub fn featured<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.featured = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `bool` for featured failed".to_string());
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
        pub fn include_changelog<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.include_changelog = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `bool` for include_changelog failed".to_string()
                });
            self
        }
        pub fn loaders<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.loaders = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for loaders failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/project/{id|slug}/version`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::Version>>, Error<()>> {
            let Self {
                client,
                id_slug,
                featured,
                game_versions,
                include_changelog,
                loaders,
            } = self;
            let id_slug = id_slug.map_err(Error::InvalidRequest)?;
            let featured = featured.map_err(Error::InvalidRequest)?;
            let game_versions = game_versions.map_err(Error::InvalidRequest)?;
            let include_changelog = include_changelog.map_err(Error::InvalidRequest)?;
            let loaders = loaders.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/project/{}/version", client.baseurl, encode_path(& id_slug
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
                .query(&QueryParam::new("featured", &featured))
                .query(&QueryParam::new("game_versions", &game_versions))
                .query(&QueryParam::new("include_changelog", &include_changelog))
                .query(&QueryParam::new("loaders", &loaders))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_project_versions",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_version`]

[`Client::get_version`]: super::Client::get_version*/
    #[derive(Debug, Clone)]
    pub struct GetVersion<'a> {
        client: &'a super::Client,
        id: Result<::std::string::String, String>,
    }
    impl<'a> GetVersion<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id: Err("id was not initialized".to_string()),
            }
        }
        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/version/{id}`
        pub async fn send(self) -> Result<ResponseValue<types::Version>, Error<()>> {
            let Self { client, id } = self;
            let id = id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/version/{}", client.baseurl, encode_path(& id.to_string()),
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
                operation_id: "get_version",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_version_from_id_or_number`]

[`Client::get_version_from_id_or_number`]: super::Client::get_version_from_id_or_number*/
    #[derive(Debug, Clone)]
    pub struct GetVersionFromIdOrNumber<'a> {
        client: &'a super::Client,
        id_slug: Result<::std::string::String, String>,
        id_number: Result<::std::string::String, String>,
    }
    impl<'a> GetVersionFromIdOrNumber<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_slug: Err("id_slug was not initialized".to_string()),
                id_number: Err("id_number was not initialized".to_string()),
            }
        }
        pub fn id_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_slug = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_slug failed"
                        .to_string()
                });
            self
        }
        pub fn id_number<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_number = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_number failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/project/{id|slug}/version/{id|number}`
        pub async fn send(self) -> Result<ResponseValue<types::Version>, Error<()>> {
            let Self { client, id_slug, id_number } = self;
            let id_slug = id_slug.map_err(Error::InvalidRequest)?;
            let id_number = id_number.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/project/{}/version/{}", client.baseurl, encode_path(& id_slug
                .to_string()), encode_path(& id_number.to_string()),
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
                operation_id: "get_version_from_id_or_number",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_versions`]

[`Client::get_versions`]: super::Client::get_versions*/
    #[derive(Debug, Clone)]
    pub struct GetVersions<'a> {
        client: &'a super::Client,
        ids: Result<::std::string::String, String>,
    }
    impl<'a> GetVersions<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                ids: Err("ids was not initialized".to_string()),
            }
        }
        pub fn ids<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ids = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for ids failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/versions`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::Version>>, Error<()>> {
            let Self { client, ids } = self;
            let ids = ids.map_err(Error::InvalidRequest)?;
            let url = format!("{}/versions", client.baseurl,);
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
                .query(&QueryParam::new("ids", &ids))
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
    /**Builder for [`Client::version_from_hash`]

[`Client::version_from_hash`]: super::Client::version_from_hash*/
    #[derive(Debug, Clone)]
    pub struct VersionFromHash<'a> {
        client: &'a super::Client,
        hash: Result<::std::string::String, String>,
        algorithm: Result<types::VersionFromHashAlgorithm, String>,
        multiple: Result<Option<bool>, String>,
    }
    impl<'a> VersionFromHash<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                hash: Err("hash was not initialized".to_string()),
                algorithm: Err("algorithm was not initialized".to_string()),
                multiple: Ok(None),
            }
        }
        pub fn hash<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.hash = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for hash failed"
                        .to_string()
                });
            self
        }
        pub fn algorithm<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::VersionFromHashAlgorithm>,
        {
            self.algorithm = value
                .try_into()
                .map_err(|_| {
                    "conversion to `VersionFromHashAlgorithm` for algorithm failed"
                        .to_string()
                });
            self
        }
        pub fn multiple<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.multiple = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `bool` for multiple failed".to_string());
            self
        }
        ///Sends a `GET` request to `/version_file/{hash}`
        pub async fn send(self) -> Result<ResponseValue<types::Version>, Error<()>> {
            let Self { client, hash, algorithm, multiple } = self;
            let hash = hash.map_err(Error::InvalidRequest)?;
            let algorithm = algorithm.map_err(Error::InvalidRequest)?;
            let multiple = multiple.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/version_file/{}", client.baseurl, encode_path(& hash.to_string()),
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
                .query(&QueryParam::new("algorithm", &algorithm))
                .query(&QueryParam::new("multiple", &multiple))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "version_from_hash",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_latest_version_from_hash`]

[`Client::get_latest_version_from_hash`]: super::Client::get_latest_version_from_hash*/
    #[derive(Debug, Clone)]
    pub struct GetLatestVersionFromHash<'a> {
        client: &'a super::Client,
        hash: Result<::std::string::String, String>,
        algorithm: Result<types::GetLatestVersionFromHashAlgorithm, String>,
        body: Result<types::builder::GetLatestVersionFromHashBody, String>,
    }
    impl<'a> GetLatestVersionFromHash<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                hash: Err("hash was not initialized".to_string()),
                algorithm: Err("algorithm was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }
        pub fn hash<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.hash = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for hash failed"
                        .to_string()
                });
            self
        }
        pub fn algorithm<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetLatestVersionFromHashAlgorithm>,
        {
            self.algorithm = value
                .try_into()
                .map_err(|_| {
                    "conversion to `GetLatestVersionFromHashAlgorithm` for algorithm failed"
                        .to_string()
                });
            self
        }
        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetLatestVersionFromHashBody>,
            <V as std::convert::TryInto<
                types::GetLatestVersionFromHashBody,
            >>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| {
                    format!(
                        "conversion to `GetLatestVersionFromHashBody` for body failed: {}",
                        s
                    )
                });
            self
        }
        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::GetLatestVersionFromHashBody,
            ) -> types::builder::GetLatestVersionFromHashBody,
        {
            self.body = self.body.map(f);
            self
        }
        ///Sends a `POST` request to `/version_file/{hash}/update`
        pub async fn send(self) -> Result<ResponseValue<types::Version>, Error<()>> {
            let Self { client, hash, algorithm, body } = self;
            let hash = hash.map_err(Error::InvalidRequest)?;
            let algorithm = algorithm.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::GetLatestVersionFromHashBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/version_file/{}/update", client.baseurl, encode_path(& hash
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
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .query(&QueryParam::new("algorithm", &algorithm))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_latest_version_from_hash",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                400u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::versions_from_hashes`]

[`Client::versions_from_hashes`]: super::Client::versions_from_hashes*/
    #[derive(Debug, Clone)]
    pub struct VersionsFromHashes<'a> {
        client: &'a super::Client,
        body: Result<types::builder::HashList, String>,
    }
    impl<'a> VersionsFromHashes<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }
        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::HashList>,
            <V as std::convert::TryInto<types::HashList>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `HashList` for body failed: {}", s));
            self
        }
        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(types::builder::HashList) -> types::builder::HashList,
        {
            self.body = self.body.map(f);
            self
        }
        ///Sends a `POST` request to `/version_files`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::HashVersionMap>, Error<()>> {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| types::HashList::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/version_files", client.baseurl,);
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
                operation_id: "versions_from_hashes",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                400u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_latest_versions_from_hashes`]

[`Client::get_latest_versions_from_hashes`]: super::Client::get_latest_versions_from_hashes*/
    #[derive(Debug, Clone)]
    pub struct GetLatestVersionsFromHashes<'a> {
        client: &'a super::Client,
        body: Result<types::builder::GetLatestVersionsFromHashesBody, String>,
    }
    impl<'a> GetLatestVersionsFromHashes<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }
        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetLatestVersionsFromHashesBody>,
            <V as std::convert::TryInto<
                types::GetLatestVersionsFromHashesBody,
            >>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| {
                    format!(
                        "conversion to `GetLatestVersionsFromHashesBody` for body failed: {}",
                        s
                    )
                });
            self
        }
        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::GetLatestVersionsFromHashesBody,
            ) -> types::builder::GetLatestVersionsFromHashesBody,
        {
            self.body = self.body.map(f);
            self
        }
        ///Sends a `POST` request to `/version_files/update`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::HashVersionMap>, Error<()>> {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::GetLatestVersionsFromHashesBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/version_files/update", client.baseurl,);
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
                operation_id: "get_latest_versions_from_hashes",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                400u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_user`]

[`Client::get_user`]: super::Client::get_user*/
    #[derive(Debug, Clone)]
    pub struct GetUser<'a> {
        client: &'a super::Client,
        id_username: Result<::std::string::String, String>,
    }
    impl<'a> GetUser<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_username: Err("id_username was not initialized".to_string()),
            }
        }
        pub fn id_username<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_username = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_username failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/user/{id|username}`
        pub async fn send(self) -> Result<ResponseValue<types::User>, Error<()>> {
            let Self { client, id_username } = self;
            let id_username = id_username.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/{}", client.baseurl, encode_path(& id_username.to_string()),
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
                operation_id: "get_user",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_user_from_auth`]

[`Client::get_user_from_auth`]: super::Client::get_user_from_auth*/
    #[derive(Debug, Clone)]
    pub struct GetUserFromAuth<'a> {
        client: &'a super::Client,
    }
    impl<'a> GetUserFromAuth<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/user`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::User>, Error<types::AuthError>> {
            let Self { client } = self;
            let url = format!("{}/user", client.baseurl,);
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
                operation_id: "get_user_from_auth",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                401u16 => {
                    Err(
                        Error::ErrorResponse(
                            ResponseValue::from_response(response).await?,
                        ),
                    )
                }
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_users`]

[`Client::get_users`]: super::Client::get_users*/
    #[derive(Debug, Clone)]
    pub struct GetUsers<'a> {
        client: &'a super::Client,
        ids: Result<::std::string::String, String>,
    }
    impl<'a> GetUsers<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                ids: Err("ids was not initialized".to_string()),
            }
        }
        pub fn ids<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ids = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for ids failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/users`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::User>>, Error<()>> {
            let Self { client, ids } = self;
            let ids = ids.map_err(Error::InvalidRequest)?;
            let url = format!("{}/users", client.baseurl,);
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
                .query(&QueryParam::new("ids", &ids))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_users",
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
    /**Builder for [`Client::get_user_projects`]

[`Client::get_user_projects`]: super::Client::get_user_projects*/
    #[derive(Debug, Clone)]
    pub struct GetUserProjects<'a> {
        client: &'a super::Client,
        id_username: Result<::std::string::String, String>,
    }
    impl<'a> GetUserProjects<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_username: Err("id_username was not initialized".to_string()),
            }
        }
        pub fn id_username<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_username = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_username failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/user/{id|username}/projects`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::Project>>, Error<()>> {
            let Self { client, id_username } = self;
            let id_username = id_username.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/{}/projects", client.baseurl, encode_path(& id_username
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
                operation_id: "get_user_projects",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_thread`]

[`Client::get_thread`]: super::Client::get_thread*/
    #[derive(Debug, Clone)]
    pub struct GetThread<'a> {
        client: &'a super::Client,
        id: Result<::std::string::String, String>,
    }
    impl<'a> GetThread<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id: Err("id was not initialized".to_string()),
            }
        }
        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/thread/{id}`
        pub async fn send(self) -> Result<ResponseValue<types::Thread>, Error<()>> {
            let Self { client, id } = self;
            let id = id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/thread/{}", client.baseurl, encode_path(& id.to_string()),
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
                operation_id: "get_thread",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_threads`]

[`Client::get_threads`]: super::Client::get_threads*/
    #[derive(Debug, Clone)]
    pub struct GetThreads<'a> {
        client: &'a super::Client,
        ids: Result<::std::string::String, String>,
    }
    impl<'a> GetThreads<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                ids: Err("ids was not initialized".to_string()),
            }
        }
        pub fn ids<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ids = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for ids failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/threads`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::Thread>>, Error<()>> {
            let Self { client, ids } = self;
            let ids = ids.map_err(Error::InvalidRequest)?;
            let url = format!("{}/threads", client.baseurl,);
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
                .query(&QueryParam::new("ids", &ids))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_threads",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_project_team_members`]

[`Client::get_project_team_members`]: super::Client::get_project_team_members*/
    #[derive(Debug, Clone)]
    pub struct GetProjectTeamMembers<'a> {
        client: &'a super::Client,
        id_slug: Result<::std::string::String, String>,
    }
    impl<'a> GetProjectTeamMembers<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_slug: Err("id_slug was not initialized".to_string()),
            }
        }
        pub fn id_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_slug = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_slug failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/project/{id|slug}/members`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::TeamMember>>, Error<()>> {
            let Self { client, id_slug } = self;
            let id_slug = id_slug.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/project/{}/members", client.baseurl, encode_path(& id_slug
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
                operation_id: "get_project_team_members",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                404u16 => Err(Error::ErrorResponse(ResponseValue::empty(response))),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::get_team_members`]

[`Client::get_team_members`]: super::Client::get_team_members*/
    #[derive(Debug, Clone)]
    pub struct GetTeamMembers<'a> {
        client: &'a super::Client,
        id: Result<::std::string::String, String>,
    }
    impl<'a> GetTeamMembers<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id: Err("id was not initialized".to_string()),
            }
        }
        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/team/{id}/members`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::TeamMember>>, Error<()>> {
            let Self { client, id } = self;
            let id = id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/team/{}/members", client.baseurl, encode_path(& id.to_string()),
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
                operation_id: "get_team_members",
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
    /**Builder for [`Client::get_teams`]

[`Client::get_teams`]: super::Client::get_teams*/
    #[derive(Debug, Clone)]
    pub struct GetTeams<'a> {
        client: &'a super::Client,
        ids: Result<::std::string::String, String>,
    }
    impl<'a> GetTeams<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                ids: Err("ids was not initialized".to_string()),
            }
        }
        pub fn ids<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ids = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for ids failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/teams`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::std::vec::Vec<::std::vec::Vec<types::TeamMember>>>,
            Error<()>,
        > {
            let Self { client, ids } = self;
            let ids = ids.map_err(Error::InvalidRequest)?;
            let url = format!("{}/teams", client.baseurl,);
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
                .query(&QueryParam::new("ids", &ids))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_teams",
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
    /**Builder for [`Client::category_list`]

[`Client::category_list`]: super::Client::category_list*/
    #[derive(Debug, Clone)]
    pub struct CategoryList<'a> {
        client: &'a super::Client,
    }
    impl<'a> CategoryList<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/tag/category`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::CategoryTag>>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/tag/category", client.baseurl,);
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
                operation_id: "category_list",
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
    /**Builder for [`Client::loader_list`]

[`Client::loader_list`]: super::Client::loader_list*/
    #[derive(Debug, Clone)]
    pub struct LoaderList<'a> {
        client: &'a super::Client,
    }
    impl<'a> LoaderList<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/tag/loader`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::LoaderTag>>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/tag/loader", client.baseurl,);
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
                operation_id: "loader_list",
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
    /**Builder for [`Client::version_list`]

[`Client::version_list`]: super::Client::version_list*/
    #[derive(Debug, Clone)]
    pub struct VersionList<'a> {
        client: &'a super::Client,
    }
    impl<'a> VersionList<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/tag/game_version`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::GameVersionTag>>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/tag/game_version", client.baseurl,);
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
                operation_id: "version_list",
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
    /**Builder for [`Client::license_list`]

[`Client::license_list`]: super::Client::license_list*/
    #[derive(Debug, Clone)]
    pub struct LicenseList<'a> {
        client: &'a super::Client,
    }
    impl<'a> LicenseList<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/tag/license`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<types::LicenseTag>>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/tag/license", client.baseurl,);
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
                operation_id: "license_list",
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
    /**Builder for [`Client::license_text`]

[`Client::license_text`]: super::Client::license_text*/
    #[derive(Debug, Clone)]
    pub struct LicenseText<'a> {
        client: &'a super::Client,
        id: Result<::std::string::String, String>,
    }
    impl<'a> LicenseText<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id: Err("id was not initialized".to_string()),
            }
        }
        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/tag/license/{id}`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<types::License>, Error<types::InvalidInputError>> {
            let Self { client, id } = self;
            let id = id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/tag/license/{}", client.baseurl, encode_path(& id.to_string()),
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
                operation_id: "license_text",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                400u16 => {
                    Err(
                        Error::ErrorResponse(
                            ResponseValue::from_response(response).await?,
                        ),
                    )
                }
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::donation_platform_list`]

[`Client::donation_platform_list`]: super::Client::donation_platform_list*/
    #[derive(Debug, Clone)]
    pub struct DonationPlatformList<'a> {
        client: &'a super::Client,
    }
    impl<'a> DonationPlatformList<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/tag/donation_platform`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::std::vec::Vec<types::DonationPlatformTag>>,
            Error<()>,
        > {
            let Self { client } = self;
            let url = format!("{}/tag/donation_platform", client.baseurl,);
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
                operation_id: "donation_platform_list",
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
    /**Builder for [`Client::report_type_list`]

[`Client::report_type_list`]: super::Client::report_type_list*/
    #[derive(Debug, Clone)]
    pub struct ReportTypeList<'a> {
        client: &'a super::Client,
    }
    impl<'a> ReportTypeList<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/tag/report_type`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<::std::string::String>>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/tag/report_type", client.baseurl,);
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
                operation_id: "report_type_list",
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
    /**Builder for [`Client::project_type_list`]

[`Client::project_type_list`]: super::Client::project_type_list*/
    #[derive(Debug, Clone)]
    pub struct ProjectTypeList<'a> {
        client: &'a super::Client,
    }
    impl<'a> ProjectTypeList<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/tag/project_type`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<::std::string::String>>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/tag/project_type", client.baseurl,);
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
                operation_id: "project_type_list",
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
    /**Builder for [`Client::side_type_list`]

[`Client::side_type_list`]: super::Client::side_type_list*/
    #[derive(Debug, Clone)]
    pub struct SideTypeList<'a> {
        client: &'a super::Client,
    }
    impl<'a> SideTypeList<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/tag/side_type`
        pub async fn send(
            self,
        ) -> Result<ResponseValue<::std::vec::Vec<::std::string::String>>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/tag/side_type", client.baseurl,);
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
                operation_id: "side_type_list",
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
    /**Builder for [`Client::forge_updates`]

[`Client::forge_updates`]: super::Client::forge_updates*/
    #[derive(Debug, Clone)]
    pub struct ForgeUpdates<'a> {
        client: &'a super::Client,
        id_slug: Result<::std::string::String, String>,
        neoforge: Result<Option<types::ForgeUpdatesNeoforge>, String>,
    }
    impl<'a> ForgeUpdates<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self {
                client: client,
                id_slug: Err("id_slug was not initialized".to_string()),
                neoforge: Ok(None),
            }
        }
        pub fn id_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.id_slug = value
                .try_into()
                .map_err(|_| {
                    "conversion to `:: std :: string :: String` for id_slug failed"
                        .to_string()
                });
            self
        }
        pub fn neoforge<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ForgeUpdatesNeoforge>,
        {
            self.neoforge = value
                .try_into()
                .map(Some)
                .map_err(|_| {
                    "conversion to `ForgeUpdatesNeoforge` for neoforge failed"
                        .to_string()
                });
            self
        }
        ///Sends a `GET` request to `/updates/{id|slug}/forge_updates.json`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<types::ForgeUpdates>,
            Error<types::InvalidInputError>,
        > {
            let Self { client, id_slug, neoforge } = self;
            let id_slug = id_slug.map_err(Error::InvalidRequest)?;
            let neoforge = neoforge.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/updates/{}/forge_updates.json", client.baseurl, encode_path(& id_slug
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
                .query(&QueryParam::new("neoforge", &neoforge))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "forge_updates",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                400u16 => {
                    Err(
                        Error::ErrorResponse(
                            ResponseValue::from_response(response).await?,
                        ),
                    )
                }
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
    /**Builder for [`Client::statistics`]

[`Client::statistics`]: super::Client::statistics*/
    #[derive(Debug, Clone)]
    pub struct Statistics<'a> {
        client: &'a super::Client,
    }
    impl<'a> Statistics<'a> {
        pub fn new(client: &'a super::Client) -> Self {
            Self { client: client }
        }
        ///Sends a `GET` request to `/statistics`
        pub async fn send(self) -> Result<ResponseValue<types::Statistics>, Error<()>> {
            let Self { client } = self;
            let url = format!("{}/statistics", client.baseurl,);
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
                operation_id: "statistics",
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
