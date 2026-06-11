use leptos::prelude::*;
use crate::models::{OptimizeRequest, OptimizeResponse};

#[server(OptimizeAction, "/api")]
pub async fn optimize_action(
    req: OptimizeRequest,
) -> Result<OptimizeResponse, ServerFnError> {
    use crate::optimizer::optimize;
    optimize(&req).map_err(|e| ServerFnError::ServerError(e))
}
