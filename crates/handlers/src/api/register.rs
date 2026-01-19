// Copyright 2025 New Vector Ltd.
//
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Element-Commercial
// Please see LICENSE files in the repository root for full details.

use std::sync::Arc;

use anyhow::anyhow;
use axum::{
    extract::{Json, State},
    response::{IntoResponse, Response},
};
use axum_extra::typed_header::TypedHeader;
use chrono::Duration;
use hyper::StatusCode;
use mas_axum_utils::InternalError;
use mas_data_model::{BoxClock, BoxRng};
use mas_matrix::HomeserverConnection;
use mas_policy::Policy;
use mas_storage::{
    BoxRepository,
    queue::{ProvisionUserJob, QueueJobRepositoryExt as _, SendPhoneAuthenticationCodeJob},
    user::{BrowserSessionRepository, UserPasswordRepository, UserPhoneRepository, UserRepository},
};
use serde::{Deserialize, Serialize};
use ulid::Ulid;
use zeroize::Zeroizing;

use crate::{
    BoundActivityTracker, Limiter, RequesterFingerprint, SiteConfig as SiteConfigState,
    passwords::PasswordManager,
};

/// Request body for sending verification code
#[derive(Debug, Deserialize)]
pub struct SendCodeRequest {
    /// Phone number (11 digits, starts with 1)
    pub phone: String,
}

/// Response for sending verification code
#[derive(Debug, Serialize)]
pub struct SendCodeResponse {
    /// Success status
    pub success: bool,
    /// HTTP status code
    pub code: u16,
    /// Message
    pub message: String,
    /// Authentication session ID (for verification)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_id: Option<String>,
}

/// Request body for submitting registration
#[derive(Debug, Deserialize)]
pub struct SubmitRegistrationRequest {
    /// Username
    pub username: String,
    /// Phone number
    pub phone: String,
    /// Verification code
    pub code: String,
    /// Password
    pub password: String,
    /// Password confirmation
    pub password_confirm: String,
    /// Display name (nickname)
    pub display_name: String,
    /// Authentication session ID (from send-code response)
    pub auth_id: String,
}

/// Response for submitting registration
#[derive(Debug, Serialize)]
pub struct SubmitRegistrationResponse {
    /// Success status
    pub success: bool,
    /// HTTP status code
    pub code: u16,
    /// Message
    pub message: String,
    /// User ID (if successful)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Session ID (if successful)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    /// Success status (always false)
    pub success: bool,
    /// HTTP status code
    pub code: u16,
    /// Error message
    pub message: String,
    /// Error code (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
}

impl ErrorResponse {
    fn new(message: String, status_code: u16) -> Self {
        Self {
            success: false,
            code: status_code,
            message,
            error_code: None,
        }
    }

    fn with_code(message: String, error_code: String, status_code: u16) -> Self {
        Self {
            success: false,
            code: status_code,
            message,
            error_code: Some(error_code),
        }
    }
}

#[tracing::instrument(name = "handlers.api.register.send_code", skip_all)]
pub(crate) async fn send_code(
    mut rng: BoxRng,
    clock: BoxClock,
    State(_site_config): State<SiteConfigState>,
    (State(limiter), requester): (State<Limiter>, RequesterFingerprint),
    mut repo: BoxRepository,
    activity_tracker: BoundActivityTracker,
    user_agent: Option<TypedHeader<headers::UserAgent>>,
    Json(request): Json<SendCodeRequest>,
) -> Result<Response, InternalError> {
    // Validate phone number format (Chinese mainland format: 11 digits, starts with 1)
    if request.phone.len() != 11
        || !request.phone.chars().all(|c| c.is_ascii_digit())
        || !request.phone.starts_with('1')
    {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Invalid phone number format".to_string(), 400)),
        )
            .into_response());
    }

    // Check rate limit
    if let Err(e) = limiter.check_registration(requester) {
        tracing::warn!(error = &e as &dyn std::error::Error);
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            axum::Json(ErrorResponse::with_code(
                "Rate limit exceeded".to_string(),
                "RATE_LIMIT".to_string(),
                429,
            )),
        )
            .into_response());
    }

    // Check if phone is already registered
    if repo.user_phone().find_by_phone(&request.phone).await?.is_some() {
        return Ok((
            StatusCode::CONFLICT,
            axum::Json(ErrorResponse::new("Phone number already registered".to_string(), 409)),
        )
            .into_response());
    }

    // Create a temporary registration session for phone authentication
    let ip_address = activity_tracker.ip();
    let user_agent_str = user_agent.map(|ua| ua.as_str().to_owned());
    
    // Create a temporary registration with a placeholder username
    // We'll update it later when the user submits the registration
    let registration = repo
        .user_registration()
        .add(
            &mut rng,
            &clock,
            format!("temp_{}", Ulid::new()), // Temporary username
            ip_address,
            user_agent_str,
            None, // No post_auth_action for API registration
        )
        .await?;

    // Create phone authentication session
    let user_phone_authentication = repo
        .user_phone()
        .add_authentication_for_registration(&mut rng, &clock, request.phone.clone(), &registration)
        .await?;

    // Schedule job to send verification code
    // Use default locale "en" for API endpoints
    repo.queue_job()
        .schedule_job(
            &mut rng,
            &clock,
            SendPhoneAuthenticationCodeJob::new(&user_phone_authentication, "en".to_string()),
        )
        .await?;

    repo.user_registration()
        .set_phone_authentication(registration, &user_phone_authentication)
        .await?;

    repo.save().await?;

    Ok((
        StatusCode::OK,
        axum::Json(SendCodeResponse {
            success: true,
            code: 200,
            message: "Verification code sent successfully".to_string(),
            auth_id: Some(user_phone_authentication.id.to_string()),
        }),
    )
        .into_response())
}

#[tracing::instrument(name = "handlers.api.register.submit", skip_all)]
pub(crate) async fn submit(
    mut rng: BoxRng,
    clock: BoxClock,
    State(password_manager): State<PasswordManager>,
    State(_site_config): State<SiteConfigState>,
    State(homeserver): State<Arc<dyn HomeserverConnection>>,
    (State(limiter), requester): (State<Limiter>, RequesterFingerprint),
    mut policy: Policy,
    mut repo: BoxRepository,
    activity_tracker: BoundActivityTracker,
    user_agent: Option<TypedHeader<headers::UserAgent>>,
    Json(request): Json<SubmitRegistrationRequest>,
) -> Result<Response, InternalError> {
    let user_agent_str = user_agent.map(|ua| ua.as_str().to_owned());

    // Validate input
    if request.username.is_empty() {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Username is required".to_string(), 400)),
        )
            .into_response());
    }

    if request.phone.len() != 11
        || !request.phone.chars().all(|c| c.is_ascii_digit())
        || !request.phone.starts_with('1')
    {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Invalid phone number format".to_string(), 400)),
        )
            .into_response());
    }

    if request.password.is_empty() {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Password is required".to_string(), 400)),
        )
            .into_response());
    }

    if request.password != request.password_confirm {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Passwords do not match".to_string(), 400)),
        )
            .into_response());
    }

    if !password_manager.is_password_complex_enough(&request.password)? {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Password is too weak".to_string(), 400)),
        )
            .into_response());
    }

    if request.display_name.is_empty() || request.display_name.len() > 255 {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Display name must be between 1 and 255 characters".to_string(), 400)),
        )
            .into_response());
    }

    // Parse auth_id
    let auth_id = request
        .auth_id
        .parse::<Ulid>()
        .map_err(|_| InternalError::from_anyhow(anyhow!("Invalid auth_id")))?;

    // Load phone authentication
    let phone_authentication = repo
        .user_phone()
        .lookup_authentication(auth_id)
        .await?
        .ok_or_else(|| InternalError::from_anyhow(anyhow!("Phone authentication not found")))?;

    // Verify phone matches
    if phone_authentication.phone != request.phone {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Phone number mismatch".to_string(), 400)),
        )
            .into_response());
    }

    // Check if already completed
    if phone_authentication.completed_at.is_some() {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Phone authentication already completed".to_string(), 400)),
        )
            .into_response());
    }

    // Save registration_id before moving phone_authentication
    let registration_id = phone_authentication
        .user_registration_id
        .ok_or_else(|| InternalError::from_anyhow(anyhow!("No registration found")))?;

    // Verify code
    let code = repo
        .user_phone()
        .find_authentication_code(&phone_authentication, &request.code)
        .await?
        .ok_or_else(|| {
            InternalError::from_anyhow(anyhow!("Invalid verification code"))
        })?;

    // Complete phone authentication
    repo.user_phone()
        .complete_authentication_with_code(&clock, phone_authentication, &code)
        .await?;

    // Check if username already exists
    if repo.user().exists(&request.username).await? {
        return Ok((
            StatusCode::CONFLICT,
            axum::Json(ErrorResponse::new("Username already taken".to_string(), 409)),
        )
            .into_response());
    }

    // Check if username is available on homeserver
    if !homeserver
        .is_localpart_available(&request.username)
        .await
        .map_err(InternalError::from_anyhow)?
    {
        return Ok((
            StatusCode::CONFLICT,
            axum::Json(ErrorResponse::new("Username not available".to_string(), 409)),
        )
            .into_response());
    }

    // Check policy
    let policy_result = policy
        .evaluate_register(mas_policy::RegisterInput {
            registration_method: mas_policy::RegistrationMethod::Password,
            username: &request.username,
            email: None,
            requester: mas_policy::Requester {
                ip_address: activity_tracker.ip(),
                user_agent: user_agent_str.clone(),
            },
        })
        .await?;

    if !policy_result.violations.is_empty() {
        let violation = &policy_result.violations[0];
        return Ok((
            StatusCode::FORBIDDEN,
            axum::Json(ErrorResponse::with_code(
                violation.msg.clone(),
                violation.code.as_ref().map(|c| c.as_str().to_string()).unwrap_or_default(),
                403,
            )),
        )
            .into_response());
    }

    // Check rate limit
    if let Err(e) = limiter.check_registration(requester) {
        tracing::warn!(error = &e as &dyn std::error::Error);
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            axum::Json(ErrorResponse::with_code(
                "Rate limit exceeded".to_string(),
                "RATE_LIMIT".to_string(),
                429,
            )),
        )
            .into_response());
    }

    // Check if phone is already used by another user
    if repo
        .user_phone()
        .count(mas_storage::user::UserPhoneFilter::new().for_phone(&request.phone))
        .await?
        > 0
    {
        return Ok((
            StatusCode::CONFLICT,
            axum::Json(ErrorResponse::new("Phone number already in use".to_string(), 409)),
        )
            .into_response());
    }

    // Load the registration associated with phone authentication
    let mut registration = repo
        .user_registration()
        .lookup(registration_id)
        .await?
        .ok_or_else(|| InternalError::from_anyhow(anyhow!("Registration not found")))?;

    // Check if registration is still valid (not expired)
    if clock.now() - registration.created_at > Duration::hours(1) {
        return Ok((
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse::new("Registration session expired".to_string(), 400)),
        )
            .into_response());
    }

    // Hash password
    let password = Zeroizing::new(request.password);
    let (version, hashed_password) = password_manager
        .hash(&mut rng, password)
        .await
        .map_err(InternalError::from_anyhow)?;

    // Clone hashed_password before moving it
    let hashed_password_clone = hashed_password.clone();

    // Set password and display name on the existing registration
    registration = repo
        .user_registration()
        .set_password(registration, hashed_password, version)
        .await?;

    registration = repo
        .user_registration()
        .set_display_name(registration, request.display_name.clone())
        .await?;

    // Complete the registration
    let _registration = repo
        .user_registration()
        .complete(&clock, registration)
        .await?;

    // Create user with the actual username (not the temporary one from registration)
    let user = repo
        .user()
        .add(&mut rng, &clock, request.username.clone())
        .await?;

    // Create browser session
    let user_session = repo
        .browser_session()
        .add(&mut rng, &clock, &user, user_agent_str)
        .await?;

    // Add phone to user
    repo.user_phone()
        .add(&mut rng, &clock, &user, request.phone)
        .await?;

    // Add password to user
    let user_password = repo
        .user_password()
        .add(
            &mut rng,
            &clock,
            &user,
            version,
            hashed_password_clone,
            None,
        )
        .await?;

    // Authenticate session with password
    repo.browser_session()
        .authenticate_with_password(&mut rng, &clock, &user_session, &user_password)
        .await?;

    // Schedule provision job
    let mut job = ProvisionUserJob::new(&user);
    job = job.set_display_name(request.display_name);
    repo.queue_job().schedule_job(&mut rng, &clock, job).await?;

    repo.save().await?;

    activity_tracker
        .record_browser_session(&clock, &user_session)
        .await;

    Ok((
        StatusCode::OK,
        axum::Json(SubmitRegistrationResponse {
            success: true,
            code: 200,
            message: "Registration successful".to_string(),
            user_id: Some(user.id.to_string()),
            session_id: Some(user_session.id.to_string()),
        }),
    )
        .into_response())
}
