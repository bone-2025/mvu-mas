// Copyright 2024, 2025 New Vector Ltd.
// Copyright 2022-2024 The Matrix.org Foundation C.I.C.
//
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Element-Commercial
// Please see LICENSE files in the repository root for full details.

use async_trait::async_trait;
use mas_data_model::{
    BrowserSession, Clock, User, UserPhone, UserPhoneAuthentication, UserPhoneAuthenticationCode,
    UserRegistration,
};
use rand_core::RngCore;
use ulid::Ulid;

use crate::{Pagination, pagination::Page, repository_impl};

/// Filter parameters for listing user phones
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct UserPhoneFilter<'a> {
    user: Option<&'a User>,
    phone: Option<&'a str>,
}

impl<'a> UserPhoneFilter<'a> {
    /// Create a new [`UserPhoneFilter`] with default values
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter for phones of a specific user
    #[must_use]
    pub fn for_user(mut self, user: &'a User) -> Self {
        self.user = Some(user);
        self
    }

    /// Filter for phones matching a specific phone number
    ///
    /// The phone number is case-insensitive
    #[must_use]
    pub fn for_phone(mut self, phone: &'a str) -> Self {
        self.phone = Some(phone);
        self
    }

    /// Get the user filter
    ///
    /// Returns [`None`] if no user filter is set
    #[must_use]
    pub fn user(&self) -> Option<&User> {
        self.user
    }

    /// Get the phone filter
    ///
    /// Returns [`None`] if no phone filter is set
    #[must_use]
    pub fn phone(&self) -> Option<&str> {
        self.phone
    }
}

/// A [`UserPhoneRepository`] helps interacting with [`UserPhone`] saved in the
/// storage backend
#[async_trait]
pub trait UserPhoneRepository: Send + Sync {
    /// The error type returned by the repository
    type Error;

    /// Lookup an [`UserPhone`] by its ID
    ///
    /// Returns `None` if no [`UserPhone`] was found
    ///
    /// # Parameters
    ///
    /// * `id`: The ID of the [`UserPhone`] to lookup
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn lookup(&mut self, id: Ulid) -> Result<Option<UserPhone>, Self::Error>;

    /// Lookup an [`UserPhone`] by its phone number for a [`User`]
    ///
    /// Returns `None` if no matching [`UserPhone`] was found
    ///
    /// # Parameters
    ///
    /// * `user`: The [`User`] for whom to lookup the [`UserPhone`]
    /// * `phone`: The phone number to lookup
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn find(&mut self, user: &User, phone: &str) -> Result<Option<UserPhone>, Self::Error>;

    /// Lookup an [`UserPhone`] by its phone number
    ///
    /// Returns `None` if no matching [`UserPhone`] was found or if multiple
    /// [`UserPhone`] are found
    ///
    /// # Parameters
    /// * `phone`: The phone number to lookup
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn find_by_phone(&mut self, phone: &str) -> Result<Option<UserPhone>, Self::Error>;

    /// Get all [`UserPhone`] of a [`User`]
    ///
    /// # Parameters
    ///
    /// * `user`: The [`User`] for whom to lookup the [`UserPhone`]
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn all(&mut self, user: &User) -> Result<Vec<UserPhone>, Self::Error>;

    /// List [`UserPhone`] with the given filter and pagination
    ///
    /// # Parameters
    ///
    /// * `filter`: The filter parameters
    /// * `pagination`: The pagination parameters
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn list(
        &mut self,
        filter: UserPhoneFilter<'_>,
        pagination: Pagination,
    ) -> Result<Page<UserPhone>, Self::Error>;

    /// Count the [`UserPhone`] with the given filter
    ///
    /// # Parameters
    ///
    /// * `filter`: The filter parameters
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn count(&mut self, filter: UserPhoneFilter<'_>) -> Result<usize, Self::Error>;

    /// Create a new [`UserPhone`] for a [`User`]
    ///
    /// Returns the newly created [`UserPhone`]
    ///
    /// # Parameters
    ///
    /// * `rng`: The random number generator to use
    /// * `clock`: The clock to use
    /// * `user`: The [`User`] for whom to create the [`UserPhone`]
    /// * `phone`: The phone number of the [`UserPhone`]
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn add(
        &mut self,
        rng: &mut (dyn RngCore + Send),
        clock: &dyn Clock,
        user: &User,
        phone: String,
    ) -> Result<UserPhone, Self::Error>;

    /// Delete a [`UserPhone`]
    ///
    /// # Parameters
    ///
    /// * `user_phone`: The [`UserPhone`] to delete
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn remove(&mut self, user_phone: UserPhone) -> Result<(), Self::Error>;

    /// Delete all [`UserPhone`] with the given filter
    ///
    /// Returns the number of deleted [`UserPhone`]s
    ///
    /// # Parameters
    ///
    /// * `filter`: The filter parameters
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the underlying repository fails
    async fn remove_bulk(&mut self, filter: UserPhoneFilter<'_>) -> Result<usize, Self::Error>;

    /// Add a new [`UserPhoneAuthentication`] for a [`BrowserSession`]
    ///
    /// # Parameters
    ///
    /// * `rng`: The random number generator to use
    /// * `clock`: The clock to use
    /// * `phone`: The phone number to add
    /// * `session`: The [`BrowserSession`] for which to add the
    ///   [`UserPhoneAuthentication`]
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying repository fails
    async fn add_authentication_for_session(
        &mut self,
        rng: &mut (dyn RngCore + Send),
        clock: &dyn Clock,
        phone: String,
        session: &BrowserSession,
    ) -> Result<UserPhoneAuthentication, Self::Error>;

    /// Add a new [`UserPhoneAuthentication`] for a [`UserRegistration`]
    ///
    /// # Parameters
    ///
    /// * `rng`: The random number generator to use
    /// * `clock`: The clock to use
    /// * `phone`: The phone number to add
    /// * `registration`: The [`UserRegistration`] for which to add the
    ///   [`UserPhoneAuthentication`]
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying repository fails
    async fn add_authentication_for_registration(
        &mut self,
        rng: &mut (dyn RngCore + Send),
        clock: &dyn Clock,
        phone: String,
        registration: &UserRegistration,
    ) -> Result<UserPhoneAuthentication, Self::Error>;

    /// Add a new [`UserPhoneAuthenticationCode`] for a
    /// [`UserPhoneAuthentication`]
    ///
    /// # Parameters
    ///
    /// * `rng`: The random number generator to use
    /// * `clock`: The clock to use
    /// * `duration`: The duration for which the code is valid
    /// * `authentication`: The [`UserPhoneAuthentication`] for which to add the
    ///   [`UserPhoneAuthenticationCode`]
    /// * `code`: The code to add
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying repository fails or if the code
    /// already exists for this session
    async fn add_authentication_code(
        &mut self,
        rng: &mut (dyn RngCore + Send),
        clock: &dyn Clock,
        duration: chrono::Duration,
        authentication: &UserPhoneAuthentication,
        code: String,
    ) -> Result<UserPhoneAuthenticationCode, Self::Error>;

    /// Lookup a [`UserPhoneAuthentication`]
    ///
    /// # Parameters
    ///
    /// * `id`: The ID of the [`UserPhoneAuthentication`] to lookup
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying repository fails
    async fn lookup_authentication(
        &mut self,
        id: Ulid,
    ) -> Result<Option<UserPhoneAuthentication>, Self::Error>;

    /// Find a [`UserPhoneAuthenticationCode`] by its code and session
    ///
    /// # Parameters
    ///
    /// * `authentication`: The [`UserPhoneAuthentication`] to find the code for
    /// * `code`: The code of the [`UserPhoneAuthentication`] to lookup
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying repository fails
    async fn find_authentication_code(
        &mut self,
        authentication: &UserPhoneAuthentication,
        code: &str,
    ) -> Result<Option<UserPhoneAuthenticationCode>, Self::Error>;

    /// Complete a [`UserPhoneAuthentication`] by using the given code
    ///
    /// Returns the completed [`UserPhoneAuthentication`]
    ///
    /// # Parameters
    ///
    /// * `clock`: The clock to use to generate timestamps
    /// * `authentication`: The [`UserPhoneAuthentication`] to complete
    /// * `code`: The [`UserPhoneAuthenticationCode`] to use
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying repository fails
    async fn complete_authentication_with_code(
        &mut self,
        clock: &dyn Clock,
        authentication: UserPhoneAuthentication,
        code: &UserPhoneAuthenticationCode,
    ) -> Result<UserPhoneAuthentication, Self::Error>;
}

repository_impl!(UserPhoneRepository:
    async fn lookup(&mut self, id: Ulid) -> Result<Option<UserPhone>, Self::Error>;
    async fn find(&mut self, user: &User, phone: &str) -> Result<Option<UserPhone>, Self::Error>;
    async fn find_by_phone(&mut self, phone: &str) -> Result<Option<UserPhone>, Self::Error>;

    async fn all(&mut self, user: &User) -> Result<Vec<UserPhone>, Self::Error>;
    async fn list(
        &mut self,
        filter: UserPhoneFilter<'_>,
        pagination: Pagination,
    ) -> Result<Page<UserPhone>, Self::Error>;
    async fn count(&mut self, filter: UserPhoneFilter<'_>) -> Result<usize, Self::Error>;

    async fn add(
        &mut self,
        rng: &mut (dyn RngCore + Send),
        clock: &dyn Clock,
        user: &User,
        phone: String,
    ) -> Result<UserPhone, Self::Error>;
    async fn remove(&mut self, user_phone: UserPhone) -> Result<(), Self::Error>;

    async fn remove_bulk(&mut self, filter: UserPhoneFilter<'_>) -> Result<usize, Self::Error>;

    async fn add_authentication_for_session(
        &mut self,
        rng: &mut (dyn RngCore + Send),
        clock: &dyn Clock,
        phone: String,
        session: &BrowserSession,
    ) -> Result<UserPhoneAuthentication, Self::Error>;

    async fn add_authentication_for_registration(
        &mut self,
        rng: &mut (dyn RngCore + Send),
        clock: &dyn Clock,
        phone: String,
        registration: &UserRegistration,
    ) -> Result<UserPhoneAuthentication, Self::Error>;

    async fn add_authentication_code(
        &mut self,
        rng: &mut (dyn RngCore + Send),
        clock: &dyn Clock,
        duration: chrono::Duration,
        authentication: &UserPhoneAuthentication,
        code: String,
    ) -> Result<UserPhoneAuthenticationCode, Self::Error>;

    async fn lookup_authentication(
        &mut self,
        id: Ulid,
    ) -> Result<Option<UserPhoneAuthentication>, Self::Error>;

    async fn find_authentication_code(
        &mut self,
        authentication: &UserPhoneAuthentication,
        code: &str,
    ) -> Result<Option<UserPhoneAuthenticationCode>, Self::Error>;

    async fn complete_authentication_with_code(
        &mut self,
        clock: &dyn Clock,
        authentication: UserPhoneAuthentication,
        code: &UserPhoneAuthenticationCode,
    ) -> Result<UserPhoneAuthentication, Self::Error>;
);

