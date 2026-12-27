-- SPDX-License-Identifier: MPL-2.0
-- Create once in the LanguageOS database. Provision the login password separately.
CREATE ROLE los_publisher LOGIN NOINHERIT;
GRANT USAGE ON SCHEMA library TO los_publisher;
GRANT SELECT ON library.latest TO los_publisher;
