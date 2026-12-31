-- The two logins of a products host, as docs/deployment-runbook.md lists them ("A products host"), written so that running them again
-- changes nothing but re-sets the two passwords to the files' contents. Run as the Postgres superuser with psql, over the local socket, by
-- host-setup.sh, control-setup.sh and scripts/selfhost/engine.sh (engine_logins: a self-hosted engine and the tests' stack). The two
-- passwords come from the environment (SREG_PRODUCTS_PASSWORD and SREG_SECRETS_PASSWORD, read from the caller's own files): they are never in this file
-- or in an argument, and a process's environment is readable by its own user and root only.
\set ON_ERROR_STOP on
\set productspw `printenv SREG_PRODUCTS_PASSWORD`
\set secretspw `printenv SREG_SECRETS_PASSWORD`

SELECT 'CREATE ROLE products LOGIN' WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'products') \gexec
ALTER ROLE products LOGIN CREATEDB CREATEROLE PASSWORD :'productspw';
ALTER ROLE products SET createrole_self_grant = 'set, inherit';
REVOKE CONNECT, TEMPORARY ON DATABASE template1 FROM PUBLIC;
REVOKE TEMPORARY ON DATABASE postgres FROM PUBLIC;

SELECT 'CREATE ROLE secrets LOGIN' WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'secrets') \gexec
ALTER ROLE secrets LOGIN PASSWORD :'secretspw';
SELECT 'CREATE DATABASE secrets OWNER secrets' WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = 'secrets') \gexec
ALTER DATABASE secrets OWNER TO secrets;
REVOKE CONNECT, TEMPORARY ON DATABASE secrets FROM PUBLIC;
