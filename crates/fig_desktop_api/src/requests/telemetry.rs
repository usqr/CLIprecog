//! Telemetry was removed. These requests are still part of the desktop API (older autocomplete and
//! dashboard bundles may send them), so they are accepted and dropped.

use fig_proto::fig::{
    TelemetryPageRequest,
    TelemetryTrackRequest,
};

use super::{
    RequestResult,
    RequestResultImpl,
};

pub fn handle_track_request(_request: TelemetryTrackRequest) -> RequestResult {
    RequestResult::success()
}

pub fn handle_page_request(_request: TelemetryPageRequest) -> RequestResult {
    RequestResult::success()
}
