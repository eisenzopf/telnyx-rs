//! `SETI Observability` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `SETI Observability` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SetiObservabilityApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SetiObservabilityApi<'a> {
    /// Retrieve Black Box Test Results
    ///
    /// `GET /seti/black_box_test_results`
    pub fn get_black_box_test_results(
        &self,
        params: GetBlackBoxTestResultsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<BlackBoxTestResultSet>> {
        self.client
            .op_body(http::Method::GET, "/seti/black_box_test_results")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `BlackBoxTestResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BlackBoxTestResult {
    /// The name of the black box test.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The average result of the black box test over the last hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<f64>,
}

/// Generated from the OpenAPI schema for `BlackBoxTestResultSet`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BlackBoxTestResultSet {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black_box_tests: Option<Vec<BlackBoxTestResult>>,
    /// The product associated with the black box test group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetBlackBoxTestResultsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[product\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetBlackBoxTestResultsParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetBlackBoxTestResultsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetBlackBoxTestResultsParamsFilter {
    /// Filter results for a specific product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}
