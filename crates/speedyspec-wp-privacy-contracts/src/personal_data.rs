//! Core's own exporter and eraser steps (wp-admin/includes/privacy-tools.php).

use serde_json::Value;

use crate::{PortError, RequestId};

/// A step core's filters ended with `wp_send_json_error( data )`.
#[derive(Clone, Debug, PartialEq)]
pub struct StepEnded {
    pub data: Value,
}

/// Core's step filters, which admin-filters.php attaches at priority 10, and its default exporters and erasers.
pub trait PersonalDataPages {
    /// `wp_privacy_process_personal_data_export_page()`; `Err(StepEnded)` is where it would end the request.
    #[allow(clippy::too_many_arguments)]
    fn export_page(
        &self,
        response: Value,
        exporter_index: i64,
        email: &str,
        page: i64,
        request: RequestId,
        send_as_email: bool,
        exporter_key: &str,
    ) -> Result<Result<Value, StepEnded>, PortError>;

    /// `wp_privacy_process_personal_data_erasure_page()`; `Err(StepEnded)` is where it would end the request.
    fn erasure_page(
        &self,
        response: Value,
        eraser_index: i64,
        email: &str,
        page: i64,
        request: RequestId,
    ) -> Result<Result<Value, StepEnded>, PortError>;

    /// Core's default exporters (`wp_register_*_personal_data_exporter()`), as default-filters.php registers them
    /// on the registration filter.
    fn default_exporters(&self) -> Value;

    /// Core's default erasers, as default-filters.php registers them.
    fn default_erasers(&self) -> Value;
}
