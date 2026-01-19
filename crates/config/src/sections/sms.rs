// Copyright 2024, 2025 New Vector Ltd.
//
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Element-Commercial
// Please see LICENSE files in the repository root for full details.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::ConfigurationSection;

fn default_endpoint() -> String {
    "https://dysmsapi.aliyuncs.com".to_owned()
}

/// Configuration related to sending SMS messages via Aliyun SMS service
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SmsConfig {
    /// Aliyun AccessKey ID
    pub access_key_id: String,

    /// Aliyun AccessKey Secret
    pub access_key_secret: String,

    /// SMS signature name
    pub sign_name: String,

    /// SMS template code
    pub template_code: String,

    /// API endpoint (default: https://dysmsapi.aliyuncs.com)
    #[serde(default = "default_endpoint")]
    pub endpoint: String,
}

impl Default for SmsConfig {
    fn default() -> Self {
        Self {
            access_key_id: String::new(),
            access_key_secret: String::new(),
            sign_name: String::new(),
            template_code: String::new(),
            endpoint: default_endpoint(),
        }
    }
}

impl ConfigurationSection for SmsConfig {
    const PATH: Option<&'static str> = Some("sms");

    fn validate(
        &self,
        _figment: &figment::Figment,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync + 'static>> {
        if self.access_key_id.is_empty() {
            return Err("sms.access_key_id is required".into());
        }

        if self.access_key_secret.is_empty() {
            return Err("sms.access_key_secret is required".into());
        }

        if self.sign_name.is_empty() {
            return Err("sms.sign_name is required".into());
        }

        if self.template_code.is_empty() {
            return Err("sms.template_code is required".into());
        }

        Ok(())
    }
}

