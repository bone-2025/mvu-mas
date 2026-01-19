-- Copyright 2025 New Vector Ltd.
--
-- SPDX-License-Identifier: AGPL-3.0-only
-- Please see LICENSE in the repository root for full details.

-- Add a table for storing phone authentication sessions
CREATE TABLE "user_phone_authentications" (
  "user_phone_authentication_id" UUID PRIMARY KEY,
  "user_session_id" UUID
    REFERENCES "user_sessions" ("user_session_id")
    ON DELETE SET NULL,
  "phone" TEXT NOT NULL,
  "created_at" TIMESTAMP WITH TIME ZONE NOT NULL,
  "completed_at" TIMESTAMP WITH TIME ZONE
);

-- A single authentication session has multiple codes, in case the user ask for re-sending
CREATE TABLE "user_phone_authentication_codes" (
  "user_phone_authentication_code_id" UUID PRIMARY KEY,
  "user_phone_authentication_id" UUID
    NOT NULL
    REFERENCES "user_phone_authentications" ("user_phone_authentication_id")
    ON DELETE CASCADE,
  "code" TEXT NOT NULL,
  "created_at" TIMESTAMP WITH TIME ZONE NOT NULL,
  "expires_at" TIMESTAMP WITH TIME ZONE NOT NULL,
  CONSTRAINT "user_phone_authentication_codes_auth_id_code_unique"
    UNIQUE ("user_phone_authentication_id", "code")
);

-- Add a table for storing user phone numbers
CREATE TABLE "user_phones" (
  "user_phone_id" UUID NOT NULL
    CONSTRAINT "user_phones_pkey"
    PRIMARY KEY,

  "user_id" UUID NOT NULL
    CONSTRAINT "user_phones_user_id_fkey"
    REFERENCES "users" ("user_id")
    ON DELETE CASCADE,

  "phone" TEXT NOT NULL,
  "created_at" TIMESTAMP WITH TIME ZONE NOT NULL,
  "confirmed_at" TIMESTAMP WITH TIME ZONE
);

-- Allow using user phone authentications for user registrations
ALTER TABLE "user_phone_authentications"
  ADD COLUMN "user_registration_id" UUID
    REFERENCES "user_registrations" ("user_registration_id")
    ON DELETE CASCADE;

-- Add phone authentication reference to user registrations
ALTER TABLE "user_registrations"
  ADD COLUMN "phone_authentication_id" UUID
    REFERENCES "user_phone_authentications" ("user_phone_authentication_id")
    ON DELETE SET NULL;

-- Add primary phone reference to users table
ALTER TABLE "users"
  ADD COLUMN "primary_user_phone_id" UUID
    CONSTRAINT "users_primary_user_phone_id_fkey"
    REFERENCES "user_phones" ("user_phone_id")
    ON DELETE SET NULL;

-- Create index for phone lookups
CREATE INDEX "user_phones_phone_idx" ON "user_phones" (LOWER("phone"));
CREATE INDEX "user_phone_authentications_user_session_fk" ON "user_phone_authentications" ("user_session_id");
CREATE INDEX "user_phone_authentications_user_registration_fk" ON "user_phone_authentications" ("user_registration_id");
CREATE INDEX "user_phone_authentication_codes_authentication_fk" ON "user_phone_authentication_codes" ("user_phone_authentication_id");

