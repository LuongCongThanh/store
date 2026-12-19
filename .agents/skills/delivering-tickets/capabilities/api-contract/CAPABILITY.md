# Capability `api-contract`

The ticket records the version of the API contract it was built on, scoped to its endpoints, so a later contract change is found by the source check instead of by a broken screen.

## When it applies

On when the project consumes an API with an OpenAPI / Swagger document (a file in the repo, or a URL on the shared environment), and the user approves. JSON only; a YAML-only contract needs the project's converter, or this capability stays off.

## Config

```json
"api-contract": {
  "enabled": true,
  "source": "https://dev.example.com/api/docs-json",
  "headers": {}
}
```

- `source`: file path or URL of the whole document. A ticket may pass another with `--source`.
- `headers`: extra request headers for a protected URL. No secret values here: a token-protected document is downloaded by the user or a project script, and `--source` points at the file.

## Steps it adds

- **Spec (phase 1, sources):** pick the path regex of the ticket's endpoints (`^/orders(/|$)`), then `<dt> check-contract --key <KEY> --pattern '<regex>' --accept`, and `<dt> check-source-fingerprint --key <KEY> --update`. Spec section 3 names each endpoint with the fields the ACs use; a field the AC needs and the contract lacks → spec question or external request, never a guess.
- **Source check** (`reference/source-check.md`): `<dt> check-contract --key <KEY>`. `CONTRACT SAME` → nothing. `CONTRACT CHANGED` → respec, which runs `--accept` once the user has approved.
- **Code:** request / response types and mocks follow the saved contract; never invent a field.

## Command

`<dt> check-contract --key <KEY> [--source <file|url>] [--pattern <regex>] [--accept]`: scopes the document to the matching paths and every schema they reference (OpenAPI 3 and Swagger 2), examples ignored. Prints `CONTRACT NEW|SAME|CHANGED` with the changed fields (`<path>: <old> -> <new>`); exit 1 on a change or an unsaved contract. `--accept` writes `.delivery/<key>/sources/api-contract.json` and `state.sources.apiContract`.
