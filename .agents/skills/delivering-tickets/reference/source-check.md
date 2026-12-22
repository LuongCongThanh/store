# Ticket sources — reading and version checks

The rule lives in SKILL.md → *Source check*; this file holds the calls. A version check reads metadata only: a body costs 20–35 KB that stays in context, a version under 1 KB.

## Sources

| `kind` | Read (phase 1, respec) | Version check (every run, before commit) | Tool |
| --- | --- | --- | --- |
| `jira` | issue fields: summary, type, description, status, sub-tasks, links | the issue's `updated` field only (no comments, no changelog); each sub-task the same | Atlassian MCP when available in the session |
| `github` | `gh issue view <n> --json title,body,labels,state,url,updatedAt` | `gh issue view <n> --json updatedAt` | `gh` CLI |
| `markdown` | the file or pasted text | sha256 of the file's content; pasted text has no remote: no check | — |
| `confluence` | the page body as Markdown, with its version | the page's version number | Atlassian MCP (capability `doc-source:confluence`) |
| `notion`, `google-docs` | the document through its MCP | its last-edited time | capability `doc-source:<kind>` |
| `url` | the public page | the page's own date; none → fetch it to a temporary file and run `<dt> save-snapshot --key <KEY> --name <source> --from <file> --check` | capability `doc-source:url` |
| `file` | the file the user gave | no remote: no check | capability `doc-source:file` |
| `openapi` | the contract scoped to the ticket's endpoints | `<dt> check-contract --key <KEY>`: it compares the scoped contract and prints only the changed fields | capability `api-contract` |

Store versions in ISO UTC (`2026-10-28T02:33:18Z`); convert a local time with a zone before comparing.

## When the tool is unavailable

An MCP server that is missing or timed out → check the session’s available connectors and retry once after reconnection. Still unavailable → one line ("Không kiểm tra được thay đổi của <source>: <error>") and ask: continue on the saved version, or wait. Before the commit, wait for that answer. The user may give a new version as a file.

## Noise

A newer `updated` is often noise. For Jira, confirm with the issue's changelog limited to `summary, description, attachment, issuelinks, subtasks` since the stored time; for GitHub, compare the body's sha256 with the snapshot's. No content change → store the new version and continue silently. Status, assignee, sprint, labels, time tracking and comments never trigger a respec.

Every other content change goes to respec, also one that seems to lie outside the ticket: respec classifies its ACs, and a change that touches none ends there with one question and no code.
