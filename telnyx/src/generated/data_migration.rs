//! `Data Migration` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Data Migration` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct DataMigrationApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> DataMigrationApi<'a> {
    /// List Migration Source coverage
    ///
    /// `GET /storage/migration_source_coverage`
    pub fn list_migration_source_coverage(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MigrationSourceCoverageParams>> {
        self.client
            .op_body(http::Method::GET, "/storage/migration_source_coverage")
    }

    /// List all Migration Sources
    ///
    /// `GET /storage/migration_sources`
    pub fn list_migration_sources(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MigrationSourceParams>> {
        self.client
            .op_body(http::Method::GET, "/storage/migration_sources")
    }

    /// Create a Migration Source
    ///
    /// `POST /storage/migration_sources`
    pub fn create_migration_source(
        &self,
        body: MigrationSourceParams,
    ) -> crate::ApiRequest<'a, MigrationSourceParams> {
        self.client
            .op_data(http::Method::POST, "/storage/migration_sources")
            .json(&body)
    }

    /// Get a Migration Source
    ///
    /// `GET /storage/migration_sources/{id}`
    pub fn get_migration_source(&self, id: &str) -> crate::ApiRequest<'a, MigrationSourceParams> {
        self.client.op_data(
            http::Method::GET,
            format!("/storage/migration_sources/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a Migration Source
    ///
    /// `DELETE /storage/migration_sources/{id}`
    pub fn delete_migration_source(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MigrationSourceParams> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/storage/migration_sources/{}", crate::transport::pct(id)),
        )
    }

    /// List all Migrations
    ///
    /// `GET /storage/migrations`
    pub fn list_migrations(&self) -> crate::ApiRequest<'a, crate::ListResponse<MigrationParams>> {
        self.client
            .op_body(http::Method::GET, "/storage/migrations")
    }

    /// Create a Migration
    ///
    /// `POST /storage/migrations`
    pub fn create_migration(
        &self,
        body: MigrationParams,
    ) -> crate::ApiRequest<'a, MigrationParams> {
        self.client
            .op_data(http::Method::POST, "/storage/migrations")
            .json(&body)
    }

    /// Get a Migration
    ///
    /// `GET /storage/migrations/{id}`
    pub fn get_migration(&self, id: &str) -> crate::ApiRequest<'a, MigrationParams> {
        self.client.op_data(
            http::Method::GET,
            format!("/storage/migrations/{}", crate::transport::pct(id)),
        )
    }

    /// Stop a Migration
    ///
    /// `POST /storage/migrations/{id}/actions/stop`
    pub fn stop_migration(&self, id: &str) -> crate::ApiRequest<'a, MigrationParams> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/storage/migrations/{}/actions/stop",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `MigrationParams`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MigrationParams {
    /// Total amount of data that has been succesfully migrated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_migrated: Option<i64>,
    /// Total amount of data found in source bucket to migrate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_to_migrate: Option<i64>,
    /// Time when data migration was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Estimated time the migration will complete.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<String>,
    /// Unique identifier for the data migration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Time when data migration was last copied from the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_copy: Option<String>,
    /// If true, will continue to poll the source bucket to ensure new data is continually migrated over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh: Option<bool>,
    /// ID of the Migration Source from which to migrate data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// Current speed of the migration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<i64>,
    /// Status of the migration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MigrationParamsStatus>,
    /// Bucket name to migrate the data into. Will default to the same name as the `source_bucket_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_bucket_name: Option<String>,
    /// Telnyx Cloud Storage region to migrate the data to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_region: Option<String>,
}

crate::open_enum! {
    /// Status of the migration.
    pub enum MigrationParamsStatus {
        /// `pending`.
        Pending => "pending",
        /// `checking`.
        Checking => "checking",
        /// `migrating`.
        Migrating => "migrating",
        /// `complete`.
        Complete => "complete",
        /// `error`.
        Error => "error",
        /// `stopped`.
        Stopped => "stopped",
    }
}

/// Generated from the OpenAPI schema for `MigrationSourceCoverageParams`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MigrationSourceCoverageParams {
    /// Cloud provider from which to migrate data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<MigrationSourceCoverageParamsProvider>,
    /// Provider region from which to migrate data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_region: Option<String>,
}

crate::open_enum! {
    /// Cloud provider from which to migrate data.
    pub enum MigrationSourceCoverageParamsProvider {
        /// `aws`.
        Aws => "aws",
    }
}

/// Generated from the OpenAPI schema for `MigrationSourceParams`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MigrationSourceParams {
    /// Bucket name to migrate the data from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket_name: Option<String>,
    /// Unique identifier for the data migration source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Cloud provider from which to migrate data. Use 'telnyx' if you want to migrate data from one Telnyx bucket to another.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<MigrationSourceParamsProvider>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_auth: Option<MigrationSourceParamsProviderAuth>,
    /// For intra-Telnyx buckets migration, specify the source bucket region in this field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_region: Option<String>,
}

crate::open_enum! {
    /// Cloud provider from which to migrate data. Use 'telnyx' if you want to migrate data from one Telnyx bucket to another.
    pub enum MigrationSourceParamsProvider {
        /// `aws`.
        Aws => "aws",
        /// `telnyx`.
        Telnyx => "telnyx",
    }
}

/// Generated from the OpenAPI schema for `MigrationSourceParamsProviderAuth`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MigrationSourceParamsProviderAuth {
    /// AWS Access Key. For Telnyx-to-Telnyx migrations, use your Telnyx API key here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_key: Option<String>,
    /// AWS Secret Access Key. For Telnyx-to-Telnyx migrations, use your Telnyx API key here as well.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_access_key: Option<String>,
}
