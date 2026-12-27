-- SPDX-License-Identifier: MPL-2.0
GRANT USAGE ON SCHEMA community TO los_portal;
GRANT SELECT ON community.editors, community.submissions, community.current_editions, community.feedback TO los_portal;
GRANT UPDATE(state,decision,reviewer,decided_at) ON community.submissions TO los_portal;
GRANT INSERT(message) ON community.feedback TO los_portal;
GRANT EXECUTE ON FUNCTION community.intake(text,uuid,jsonb,text,text,integer) TO los_portal;
ALTER FUNCTION community.intake(text,uuid,jsonb,text,text,integer) SECURITY DEFINER SET search_path=pg_catalog,pg_temp;
GRANT SELECT, INSERT, UPDATE, DELETE ON community.desks TO los_portal;
