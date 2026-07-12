//! `Fine Tuning` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Fine Tuning` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct FineTuningApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> FineTuningApi<'a> {
    /// List fine tuning jobs
    ///
    /// `GET /ai/fine_tuning/jobs`
    pub fn get_finetuningjob_public_finetuning_get(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<FineTuningJob>> {
        self.client
            .op_body(http::Method::GET, "/ai/fine_tuning/jobs")
    }

    /// Create a fine tuning job
    ///
    /// `POST /ai/fine_tuning/jobs`
    pub fn create_new_finetuningjob_public_finetuning_post(
        &self,
        body: CreateFineTuningJobRequest,
    ) -> crate::ApiRequest<'a, FineTuningJob> {
        self.client
            .op_body(http::Method::POST, "/ai/fine_tuning/jobs")
            .json(&body)
    }

    /// Get a fine tuning job
    ///
    /// `GET /ai/fine_tuning/jobs/{job_id}`
    pub fn get_finetuningjob_public_finetuning_job_id_get(
        &self,
        job_id: &str,
    ) -> crate::ApiRequest<'a, FineTuningJob> {
        self.client.op_body(
            http::Method::GET,
            format!("/ai/fine_tuning/jobs/{}", crate::transport::pct(job_id)),
        )
    }

    /// Cancel a fine tuning job
    ///
    /// `POST /ai/fine_tuning/jobs/{job_id}/cancel`
    pub fn cancel_new_finetuningjob_public_finetuning_post(
        &self,
        job_id: &str,
    ) -> crate::ApiRequest<'a, FineTuningJob> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/ai/fine_tuning/jobs/{}/cancel",
                crate::transport::pct(job_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateFineTuningJobRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateFineTuningJobRequest {
    /// The hyperparameters used for the fine-tuning job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<CreateFineTuningJobRequestHyperparameters>,
    /// The base model that is being fine-tuned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Optional suffix to append to the fine tuned model's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    /// The storage bucket or object used for training.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub training_file: Option<String>,
}

/// The hyperparameters used for the fine-tuning job.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateFineTuningJobRequestHyperparameters {
    /// The number of epochs to train the model for. An epoch refers to one full cycle through the training dataset. 'auto' decides the optimal number of epochs based on the size of the dataset. If setting the number manually, we support any number between 1 and 50 epochs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n_epochs: Option<i64>,
}

/// The `fine_tuning.job` object represents a fine-tuning job that has been created through the API.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FineTuningJob {
    /// The Unix timestamp (in seconds) for when the fine-tuning job was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    /// The Unix timestamp (in seconds) for when the fine-tuning job was finished. The value will be null if the fine-tuning job is still running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<i64>,
    /// The hyperparameters used for the fine-tuning job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<FineTuningJobHyperparameters>,
    /// The name of the fine-tuned model that is being created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The base model that is being fine-tuned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The organization that owns the fine-tuning job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// The current status of the fine-tuning job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<FineTuningJobStatus>,
    /// The total number of billable tokens processed by this fine-tuning job. The value will be null if the fine-tuning job is still running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trained_tokens: Option<i64>,
    /// The storage bucket or object used for training.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub training_file: Option<String>,
}

/// The hyperparameters used for the fine-tuning job.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FineTuningJobHyperparameters {
    /// The number of epochs to train the model for. An epoch refers to one full cycle through the training dataset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n_epochs: Option<i64>,
}

crate::open_enum! {
    /// The current status of the fine-tuning job.
    pub enum FineTuningJobStatus {
        /// `queued`.
        Queued => "queued",
        /// `running`.
        Running => "running",
        /// `succeeded`.
        Succeeded => "succeeded",
        /// `failed`.
        Failed => "failed",
        /// `cancelled`.
        Cancelled => "cancelled",
    }
}
