// Copyright 2025 New Vector Ltd.
//
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Element-Commercial
// Please see LICENSE files in the repository root for full details.

//! Helps sending SMS messages to users via Aliyun SMS service

#![deny(missing_docs)]

mod aliyun_client;
mod sms_sender;

pub use self::{
    aliyun_client::{AliyunSmsClient, AliyunSmsConfig, AliyunSmsError},
    sms_sender::SmsSender,
};

