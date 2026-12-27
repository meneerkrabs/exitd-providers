# Authorized integration checks

Only run against an approved, dedicated test service. Do not supply production credentials. Each service must actually exercise its own integration before returning HTTP 200 application/json with boolean `ok: true`. This is a contract on that service's verdict, not an independent proof of tunnel operation. A generic liveness URL is not a provider test.

1. Use a separate main-only GitHub Environment for each opaque slot (`provider-01` to `provider-28`). Set only its environment secret `TEST_URL` to an approved HTTPS GET endpoint. No inline credentials, query, redirect, ports, private addresses, headers or accounts. Do not define a fallback repository or organization secret with that name.
2. Run Authorized integration contracts manually on main for that slot. Missing URL fails the selected check. No secret is needed for offline CI.
3. After confirming the test, add its slot name to repository variable `ENABLED_SLOTS` (space separated). Enabled slots are checked at 05:27 UTC daily; without any enabled slot the schedule skips. No unselected integration is certified. Matrix jobs are isolated and independent. Public metadata includes job names, timing and outcome. Keep the mapping private.

Review any change to main, environment policies or workflows before enabling secrets. People who can change trusted code can expose secrets. Do not enable debug logging. Revoke a test URL at its issuer before removing the environment secret. No response body or URL is intentionally logged or uploaded.
