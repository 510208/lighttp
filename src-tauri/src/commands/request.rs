use crate::models::{RequestPayload, ResponsePayload};
use crate::services::cookies::{CookieManager, RequestCookieJar};
use crate::services::http::execute_request;
use futures_util::future::{AbortHandle, Abortable};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Default)]
pub struct RequestExecutions(Mutex<HashMap<String, AbortHandle>>);

#[tauri::command]
pub async fn handle_request(
    payload: RequestPayload,
    request_id: String,
    executions: State<'_, RequestExecutions>,
    cookies: State<'_, Arc<CookieManager>>,
) -> Result<ResponsePayload, String> {
    let (handle, registration) = AbortHandle::new_pair();
    executions
        .0
        .lock()
        .map_err(|error| error.to_string())?
        .insert(request_id.clone(), handle);

    // Dropping execute_request also drops its client, stream, and connection.
    let jar = Arc::new(RequestCookieJar::new(
        Arc::clone(cookies.inner()),
        &payload.cookie_ids,
    ));
    let result = Abortable::new(
        execute_request(payload, Some(Arc::clone(&jar))),
        registration,
    )
    .await;
    executions
        .0
        .lock()
        .map_err(|error| error.to_string())?
        .remove(&request_id);
    let response = result.map_err(|_| "Request cancelled".to_string())?;
    if let Some(error) = jar.take_error() {
        return Err(error);
    }
    Ok(response)
}

#[tauri::command]
pub fn cancel_request(
    request_id: String,
    executions: State<'_, RequestExecutions>,
) -> Result<(), String> {
    if let Some(handle) = executions
        .0
        .lock()
        .map_err(|error| error.to_string())?
        .remove(&request_id)
    {
        handle.abort();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::pending;

    // 與 cancel_request 相同的機制：取出 handle 並 abort 後，
    // 進行中的請求應立即以 Aborted 結束，而不是等到逾時。
    #[tokio::test]
    async fn aborting_stored_handle_cancels_pending_request() {
        let executions = RequestExecutions::default();
        let (handle, registration) = AbortHandle::new_pair();
        executions
            .0
            .lock()
            .unwrap()
            .insert("request".to_string(), handle);

        let request = Abortable::new(pending::<ResponsePayload>(), registration);
        let stored = executions
            .0
            .lock()
            .unwrap()
            .remove("request")
            .expect("handle should be registered");
        stored.abort();

        assert!(request.await.is_err());
        assert!(executions.0.lock().unwrap().is_empty());
    }

    // 尚未註冊的 request_id 取消時不應 panic，直接忽略即可。
    #[test]
    fn cancel_unknown_request_is_ignored() {
        let executions = RequestExecutions::default();
        let stored = executions.0.lock().unwrap().remove("missing");
        assert!(stored.is_none());
    }
}
