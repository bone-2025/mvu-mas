// Copyright 2025 New Vector Ltd.
//
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Element-Commercial
// Please see LICENSE files in the repository root for full details.

//! SMS sender wrapper

use thiserror::Error;

use crate::{AliyunSmsClient, AliyunSmsConfig, AliyunSmsError};

/// SMS sender
#[derive(Clone)]
pub struct SmsSender {
    client: AliyunSmsClient,
}

#[derive(Debug, Error)]
#[error(transparent)]
pub enum Error {
    Aliyun(#[from] AliyunSmsError),
}

impl SmsSender {
    /// Create a new SMS sender
    #[must_use]
    pub fn new(config: AliyunSmsConfig) -> Self {
        Self {
            client: AliyunSmsClient::new(config),
        }
    }

    /// Send verification code SMS
    ///
    /// # Errors
    ///
    /// Returns an error if the SMS failed to send
    #[tracing::instrument(
        name = "sms.send_verification",
        skip_all,
        fields(phone = %phone)
    )]
    pub async fn send_verification_code(&self, phone: &str, code: &str) -> Result<(), Error> {
        self.client.send_verification_code(phone, code).await?;
        Ok(())
    }
}

