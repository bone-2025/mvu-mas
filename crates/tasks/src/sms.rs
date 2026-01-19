// Copyright 2024, 2025 New Vector Ltd.
// Copyright 2023, 2024 The Matrix.org Foundation C.I.C.
//
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Element-Commercial
// Please see LICENSE files in the repository root for full details.

use async_trait::async_trait;
use chrono::Duration;
use mas_sms::SmsSender;
use mas_storage::queue::SendPhoneAuthenticationCodeJob;
use rand::{Rng, distributions::Uniform};
use tracing::info;

use crate::{
    State,
    new_queue::{JobContext, JobError, RunnableJob},
};

#[async_trait]
impl RunnableJob for SendPhoneAuthenticationCodeJob {
    #[tracing::instrument(
        name = "job.send_phone_authentication_code",
        fields(user_phone_authentication.id = %self.user_phone_authentication_id()),
        skip_all,
    )]
    async fn run(&self, state: &State, _context: JobContext) -> Result<(), JobError> {
        let clock = state.clock();
        let sms_sender = state.sms_sender();
        let mut rng = state.rng();
        let mut repo = state.repository().await.map_err(JobError::retry)?;

        let user_phone_authentication = repo
            .user_phone()
            .lookup_authentication(self.user_phone_authentication_id())
            .await
            .map_err(JobError::retry)?
            .ok_or(JobError::fail(anyhow::anyhow!(
                "User phone authentication not found"
            )))?;

        if user_phone_authentication.completed_at.is_some() {
            return Err(JobError::fail(anyhow::anyhow!(
                "User phone authentication already completed"
            )));
        }

        // Load the browser session, if any
        let browser_session =
            if let Some(browser_session) = user_phone_authentication.user_session_id {
                Some(
                    repo.browser_session()
                        .lookup(browser_session)
                        .await
                        .map_err(JobError::retry)?
                        .ok_or(JobError::fail(anyhow::anyhow!(
                            "Failed to load browser session"
                        )))?,
                )
            } else {
                None
            };

        // Load the registration, if any
        let registration =
            if let Some(registration_id) = user_phone_authentication.user_registration_id {
                Some(
                    repo.user_registration()
                        .lookup(registration_id)
                        .await
                        .map_err(JobError::retry)?
                        .ok_or(JobError::fail(anyhow::anyhow!(
                            "Failed to load user registration"
                        )))?,
                )
            } else {
                None
            };

        // Generate a new 6-digit authentication code
        let range = Uniform::<u32>::from(0..1_000_000);
        let code = rng.sample(range);
        let code = format!("{code:06}");
        let code = repo
            .user_phone()
            .add_authentication_code(
                &mut rng,
                clock,
                Duration::minutes(5), // TODO: make this configurable
                &user_phone_authentication,
                code.clone(),
            )
            .await
            .map_err(JobError::retry)?;

        info!("Sending SMS verification code to {}", user_phone_authentication.phone);

        sms_sender
            .send_verification_code(&user_phone_authentication.phone, &code.code)
            .await
            .map_err(JobError::fail)?;

        repo.save().await.map_err(JobError::fail)?;

        Ok(())
    }
}

