use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{header, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::net::SocketAddr;
use std::time::Duration;

use crate::{errors::AppError, state::AppState};

pub(crate) const OPERATOR_AUTH_HEADER: &str = "x-vel-operator-token";
pub(crate) const WORKER_AUTH_HEADER: &str = "x-vel-worker-token";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RouteExposureClass {
    LocalPublic,
    OperatorAuthenticated,
    WorkerAuthenticated,
    FutureExternal,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct HttpExposurePolicy {
    pub(crate) operator_api_token: Option<String>,
    pub(crate) worker_api_token: Option<String>,
    pub(crate) strict_auth: bool,
}

impl HttpExposurePolicy {
    pub(crate) fn from_env() -> Self {
        Self {
            operator_api_token: std::env::var("VEL_OPERATOR_API_TOKEN").ok(),
            worker_api_token: std::env::var("VEL_WORKER_API_TOKEN").ok(),
            strict_auth: env_flag_enabled("VEL_STRICT_HTTP_AUTH"),
        }
    }
}

pub(crate) fn env_flag_enabled(name: &str) -> bool {
    matches!(
        std::env::var(name).ok().as_deref(),
        Some("1" | "true" | "TRUE" | "yes" | "YES" | "on" | "ON")
    )
}

#[derive(Debug, Clone)]
pub(crate) struct ExposureGate {
    pub(crate) class: RouteExposureClass,
    pub(crate) policy: HttpExposurePolicy,
}

impl ExposureGate {
    pub(crate) fn new(class: RouteExposureClass, policy: HttpExposurePolicy) -> Self {
        Self { class, policy }
    }
}

pub(crate) fn extract_bearer_token(request: &Request<Body>) -> Option<&str> {
    request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

pub(crate) fn extract_header_token<'a>(
    request: &'a Request<Body>,
    header_name: &str,
) -> Option<&'a str> {
    request
        .headers()
        .get(header_name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

pub(crate) fn expected_token_for_class(
    class: RouteExposureClass,
    policy: &HttpExposurePolicy,
) -> Option<(&'static str, &str)> {
    match class {
        RouteExposureClass::LocalPublic => None,
        RouteExposureClass::OperatorAuthenticated => policy
            .operator_api_token
            .as_deref()
            .map(|token| (OPERATOR_AUTH_HEADER, token)),
        RouteExposureClass::WorkerAuthenticated => policy
            .worker_api_token
            .as_deref()
            .map(|token| (WORKER_AUTH_HEADER, token)),
        RouteExposureClass::FutureExternal => Some((OPERATOR_AUTH_HEADER, "")),
    }
}

pub(crate) fn unauthorized_response(class: RouteExposureClass) -> Response {
    match class {
        RouteExposureClass::OperatorAuthenticated => (
            StatusCode::UNAUTHORIZED,
            format!("missing or invalid auth token in {OPERATOR_AUTH_HEADER} or Authorization"),
        )
            .into_response(),
        RouteExposureClass::WorkerAuthenticated => (
            StatusCode::UNAUTHORIZED,
            format!("missing or invalid auth token in {WORKER_AUTH_HEADER} or Authorization"),
        )
            .into_response(),
        RouteExposureClass::FutureExternal => (
            StatusCode::FORBIDDEN,
            "future_external route class is disabled by default",
        )
            .into_response(),
        RouteExposureClass::LocalPublic => {
            (StatusCode::INTERNAL_SERVER_ERROR, "invalid exposure class").into_response()
        }
    }
}

pub(crate) async fn enforce_exposure_gate(
    axum::extract::State(gate): axum::extract::State<ExposureGate>,
    request: Request<Body>,
    next: Next,
) -> Response {
    if gate.class == RouteExposureClass::LocalPublic {
        return next.run(request).await;
    }

    if gate.class == RouteExposureClass::FutureExternal {
        return unauthorized_response(gate.class);
    }

    let Some((header_name, expected_token)) = expected_token_for_class(gate.class, &gate.policy)
    else {
        return if gate.policy.strict_auth {
            unauthorized_response(gate.class)
        } else if is_non_loopback_request(&request) {
            unauthorized_response(gate.class)
        } else {
            next.run(request).await
        };
    };

    let provided =
        extract_header_token(&request, header_name).or_else(|| extract_bearer_token(&request));
    match provided {
        Some(token) if token == expected_token => next.run(request).await,
        _ => unauthorized_response(gate.class),
    }
}

pub(crate) async fn enforce_public_linking_abuse_guard(
    axum::extract::State(state): axum::extract::State<AppState>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let Some((bucket, max_requests, window)) = public_linking_limit(request.uri().path()) else {
        return next.run(request).await;
    };
    let remote_ip = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let key = format!("{bucket}:{remote_ip}");

    if !state
        .public_linking_rate_limiter
        .allow(key, max_requests, window)
        .await
    {
        return AppError::too_many_requests(
            "public linking rate limit exceeded; wait before retrying",
        )
        .into_response();
    }

    next.run(request).await
}

fn public_linking_limit(path: &str) -> Option<(&'static str, usize, Duration)> {
    match path {
        "/v1/linking/prompts" => Some(("public-linking-prompt", 20, Duration::from_secs(60))),
        "/v1/linking/public-redeem" => Some(("public-linking-redeem", 8, Duration::from_secs(60))),
        "/v1/linking/companions/redeem" => Some((
            "public-linking-companion-redeem",
            8,
            Duration::from_secs(60),
        )),
        "/v1/linking/companions/bootstrap" => Some((
            "public-linking-companion-bootstrap",
            120,
            Duration::from_secs(60),
        )),
        "/v1/linking/companions/cluster/workers" => Some((
            "public-linking-companion-cluster-workers",
            120,
            Duration::from_secs(60),
        )),
        "/v1/linking/companions/conversations" => Some((
            "public-linking-companion-conversations",
            120,
            Duration::from_secs(60),
        )),
        "/v1/linking/public-revoke" => Some(("public-linking-revoke", 20, Duration::from_secs(60))),
        _ if path.starts_with("/v1/linking/companions/conversations/")
            && path.ends_with("/messages") =>
        {
            Some((
                "public-linking-companion-conversation-messages",
                120,
                Duration::from_secs(60),
            ))
        }
        _ => None,
    }
}

fn is_non_loopback_request(request: &Request<Body>) -> bool {
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| !info.0.ip().is_loopback())
        .unwrap_or(false)
}
