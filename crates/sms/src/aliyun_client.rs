// Copyright 2025 New Vector Ltd.
//
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Element-Commercial
// Please see LICENSE files in the repository root for full details.

//! Aliyun SMS client implementation

use std::collections::HashMap;

use base64ct::Encoding;
use chrono::Utc;
use hmac::{Hmac, Mac};
use mas_http::reqwest_client;
use reqwest::Client;
use serde::Deserialize;
use sha1::Sha1;
use thiserror::Error;
use urlencoding::encode;

type HmacSha1 = Hmac<Sha1>;

/// Configuration for Aliyun SMS service
#[derive(Debug, Clone)]
pub struct AliyunSmsConfig {
    /// AccessKey ID
    pub access_key_id: String,
    /// AccessKey Secret
    pub access_key_secret: String,
    /// SMS signature
    pub sign_name: String,
    /// SMS template code
    pub template_code: String,
    /// API endpoint (default: https://dysmsapi.aliyuncs.com)
    pub endpoint: String,
}

impl Default for AliyunSmsConfig {
    fn default() -> Self {
        Self {
            access_key_id: String::new(),
            access_key_secret: String::new(),
            sign_name: String::new(),
            template_code: String::new(),
            endpoint: "https://dysmsapi.aliyuncs.com".to_string(),
        }
    }
}

/// Aliyun SMS client
#[derive(Clone)]
pub struct AliyunSmsClient {
    config: AliyunSmsConfig,
    client: Client,
}

/// Errors that can occur when using the Aliyun SMS client
#[derive(Debug, Error)]
pub enum AliyunSmsError {
    /// HTTP request failed
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    /// Aliyun API returned an error
    #[error("Aliyun API error: {0}")]
    Api(String),
    /// The response from Aliyun API was invalid or could not be parsed
    #[error("Invalid response format")]
    InvalidResponse,
}

#[derive(Debug, Deserialize)]
struct AliyunSmsResponse {
    #[serde(rename = "Code")]
    code: String,
    #[serde(rename = "Message")]
    message: Option<String>,
    #[serde(rename = "RequestId")]
    request_id: Option<String>,
}

impl AliyunSmsClient {
    /// Create a new Aliyun SMS client
    #[must_use]
    pub fn new(config: AliyunSmsConfig) -> Self {
        Self {
            config,
            client: reqwest_client(),
        }
    }

    /// Send SMS verification code
    ///
    /// # Errors
    ///
    /// Returns an error if the SMS failed to send
    #[tracing::instrument(
        name = "sms.send_verification_code",
        skip_all,
        fields(phone = %phone)
    )]
    pub async fn send_verification_code(&self, phone: &str, code: &str) -> Result<(), AliyunSmsError> {
        let mut params = HashMap::new();
        params.insert("PhoneNumbers", phone.to_string());
        params.insert("SignName", self.config.sign_name.clone());
        params.insert("TemplateCode", self.config.template_code.clone());
        
        let template_param = serde_json::json!({
            "code": code
        });
        params.insert("TemplateParam", template_param.to_string());

        self.send_sms(&params).await
    }

    async fn send_sms(&self, params: &HashMap<&str, String>) -> Result<(), AliyunSmsError> {
        use std::time::{SystemTime, UNIX_EPOCH};

        // Common parameters
        // 阿里云 API 要求时间戳格式为 ISO 8601: YYYY-MM-DDThh:mm:ssZ
        let timestamp = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        
        let mut all_params = HashMap::new();
        all_params.insert("Action", "SendSms".to_string());
        all_params.insert("Version", "2017-05-25".to_string());
        all_params.insert("AccessKeyId", self.config.access_key_id.clone());
        all_params.insert("Timestamp", timestamp);
        all_params.insert("SignatureMethod", "HMAC-SHA1".to_string());
        all_params.insert("SignatureVersion", "1.0".to_string());
        // Generate a unique nonce using timestamp and nanoseconds
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
            .to_string();
        all_params.insert("SignatureNonce", nonce);
        all_params.insert("Format", "JSON".to_string());
        all_params.insert("RegionId", "cn-hangzhou".to_string());

        // Add custom parameters
        for (key, value) in params {
            all_params.insert(*key, value.clone());
        }

        // Generate signature (must be done before adding Signature to params)
        let signature = self.generate_signature(&all_params)?;
        all_params.insert("Signature", signature);

        // Build query string
        let mut query_parts: Vec<String> = all_params
            .iter()
            .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
            .collect();
        query_parts.sort();

        let query_string = query_parts.join("&");
        let url = format!("{}?{}", self.config.endpoint, query_string);

        // Send request
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            return Err(AliyunSmsError::Api(format!(
                "HTTP {}: {}",
                status.as_u16(),
                text
            )));
        }

        let api_response: AliyunSmsResponse = serde_json::from_str(&text)
            .map_err(|_| AliyunSmsError::InvalidResponse)?;

        if api_response.code == "OK" {
            tracing::info!(
                request_id = ?api_response.request_id,
                "SMS sent successfully"
            );
            Ok(())
        } else {
            let error_msg = api_response.message
                .unwrap_or_else(|| "Unknown error".to_string());
            Err(AliyunSmsError::Api(format!(
                "Code: {}, Message: {}",
                api_response.code,
                error_msg
            )))
        }
    }

    fn generate_signature(&self, params: &HashMap<&str, String>) -> Result<String, AliyunSmsError> {
        // Sort parameters by key (dictionary order)
        let mut sorted_params: Vec<(&str, &String)> = params.iter().map(|(k, v)| (*k, v)).collect();
        sorted_params.sort_by_key(|(k, _)| *k);

        // Build query string with RFC 3986 encoding
        // Note: urlencoding::encode uses RFC 3986 encoding, which is what Aliyun requires
        let query_string = sorted_params
            .iter()
            .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
            .collect::<Vec<_>>()
            .join("&");

        // Build string to sign: HTTP_METHOD&%2F&{encoded_query_string}
        // The "/" must be encoded as %2F
        let string_to_sign = format!("GET&%2F&{}", encode(&query_string));

        // Calculate HMAC-SHA1 with key: {AccessKeySecret}&
        // Note: Aliyun requires the secret key to end with "&"
        let secret_key = format!("{}&", self.config.access_key_secret);
        let mut mac = HmacSha1::new_from_slice(secret_key.as_bytes())
            .map_err(|e| AliyunSmsError::Api(format!("Failed to create HMAC: {}", e)))?;
        mac.update(string_to_sign.as_bytes());
        let result = mac.finalize();
        let signature = base64ct::Base64::encode_string(result.into_bytes().as_slice());

        Ok(signature)
    }
}

