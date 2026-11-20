# folio API

REST, mounted on PocketBase at `/api/folio`. Auth is PocketBase's: send a user
token as the `Authorization` header. Anonymous requests get 401.

```bash
TOKEN=$(curl -s -X POST localhost:8090/api/collections/users/auth-with-password \
  -H 'Content-Type: application/json' \
  -d '{"identity":"you@example.com","password":"..."}' | jq -r .token)
```

`{project}` accepts the project id or `client/domain/slug`. A slug is only
unique within its domain, so a bare slug is refused with a 400. The ref has two
slashes, so send it as one escaped segment: `/projects/acme%2Fweb%2Fredesign`.
Every project read carries its `ref`.

## Status codes

| Code | Meaning |
| --- | --- |
| 400 | validation failed; body carries `field` and `reason` |
| 401 | no or invalid token |
| 403 | a member without the required role |
| 404 | absent, or a project the caller is not a member of |
| 409 | slug already taken, or an ADR that changed or can no longer change |
| 207 | batch write partly succeeded; body lists `created` and `errors` |

## Clients and domains

| Method | Path | Role |
| --- | --- | --- |
| GET | `/clients` | client member, domain member, or granted a project under it |
| PATCH | `/clients/{client}` | client owner |
| POST | `/clients/{client}/domains` | client owner |
| PATCH | `/clients/{client}/domains/{domain}` | domain owner or client owner |
| GET | `/domains` | domain member, client owner, or granted a project in it |

Each domain carries `client_id`, `client_slug` and its roster in `members`.

`POST /clients/{client}/domains` takes `name`, optional `slug` (derived from the
name) and `descr`. Every domain created this way starts with a project named
`default`, owned by the creator. The first boot after this shipped gave one to
each existing domain that had no projects, once; a domain whose projects are all
deleted later stays empty. A project created without a domain still gets its own
new client and domain, and that project is the domain's first, with no extra
`default`.

## Projects

| Method | Path | Role |
| --- | --- | --- |
| GET | `/projects?archived=true` | member |
| POST | `/projects` | any user, becomes owner; with `domain_id`, a member of that domain or an owner of its client |
| GET | `/projects/{project}` | member |
| PATCH | `/projects/{project}` | editor |
| DELETE | `/projects/{project}` | owner |
| POST | `/projects/{project}/members` | owner |
| PATCH | `/projects/{project}/members/{user}` | owner |
| DELETE | `/projects/{project}/members/{user}` | owner |

`POST /projects` derives the slug from the name when one is not supplied.
Project names are unique within a domain, ignoring case and surrounding
spaces. A duplicate is numbered rather than refused: creating "API" where "API"
exists makes "API #2" (slug `api-2`), then "API #3", and the existing project
keeps its name. A rename into a taken name is numbered the same way. A slug you
supply is never rewritten, so one that is taken is a 409. Members are added by email, and the last owner can be neither removed nor
demoted.

```bash
curl -X POST localhost:8090/api/folio/projects -H "Authorization: $TOKEN" \
  -d '{"name":"Search Rewrite"}'          # -> slug "search-rewrite"

curl -X POST localhost:8090/api/folio/projects/acme%2Fweb%2Fsearch-rewrite/members \
  -H "Authorization: $TOKEN" -d '{"email":"bob@example.com","role":"editor"}'
```

## Tickets

A ticket is a unit of work under a project: a bug, a feature, an
investigation. Plans, journal and docs each carry an optional `ticket_id`,
so the same three kinds of record hang off a ticket or sit loose under the
project.

| Method | Path | Role |
| --- | --- | --- |
| GET | `/projects/{project}/tickets?status=open,in_progress` | member |
| POST | `/projects/{project}/tickets` | editor |
| GET | `/projects/{project}/tickets/{slug}` | member |
| GET | `/projects/{project}/tickets/{slug}/brief` | member |
| GET | `/tickets/{ticket}` | member |
| GET | `/tickets/{ticket}/brief` | member |
| PATCH | `/tickets/{ticket}` | editor |
| DELETE | `/tickets/{ticket}` | editor |

Filters: `status`, `priority`, `assignee`, `tags`, `q`, `limit`, `offset`.
Status: `open`, `in_progress`, `blocked`, `pending`, `done`, `cancelled`. Priority:
`low`, `medium`, `high`.

The slug is derived from the title when omitted, and is unique per project.
Every read reports `progress`, counted from the ticket's children the same way a
plan's is. `external_ref` names the same work in another tracker.

A closed ticket reopens; a cancelled one does not. Deleting a ticket detaches
its plans, journal and docs rather than deleting them: they fall back to
the project.

```bash
curl -X POST localhost:8090/api/folio/projects/search-rewrite/tickets \
  -H "Authorization: $TOKEN" -d '{
    "title":"Search ranking ignores recency","priority":"high",
    "external_ref":"FOLIO-31","tags":["search","bug"]}'   # -> slug "search-ranking-ignores-recency"

curl -X PATCH localhost:8090/api/folio/tickets/$ID -H "Authorization: $TOKEN" \
  -d '{"status":"in_progress"}'
```

`brief` returns the ticket with everything filed under it in one response:
`ticket`, `children`, `plans`, `journal`, `docs`. Children come back open first, so the
next step is the first row. Journal entries are capped at the 10 most recent; `recent_journal`
overrides that. Empty collections are `[]`, never `null`.

```bash
curl localhost:8090/api/folio/tickets/$ID/brief?recent_journal=3 -H "Authorization: $TOKEN"
```

Filing a child under a ticket in another project is rejected, so a ticket
reference cannot pull a record across a project boundary.

## Plans

| Method | Path | Role |
| --- | --- | --- |
| GET | `/projects/{project}/plans?status=active,draft` | member |
| POST | `/projects/{project}/plans` | editor |
| GET | `/plans/{plan}` | member |
| PATCH | `/plans/{plan}` | editor |
| DELETE | `/plans/{plan}` | editor |

A plan carries its tickets in the same call, under `issues`, and every read
reports `progress` (cancelled tickets excluded). Deleting a plan detaches its
tickets. A plan filed under a ticket passes its `ticket_id` down to the tickets
created with it, so
the ticket's progress counts work planned under it.

```bash
curl -X POST localhost:8090/api/folio/projects/search-rewrite/plans \
  -H "Authorization: $TOKEN" -d '{
    "title":"Ship full text search","status":"active",
    "issues":[{"title":"design the index"},{"title":"write the adapter","priority":"high"}]}'
```

Status: `draft`, `active`, `done`, `abandoned`.

## Logs

The work log: titled, searchable entries documenting what was built, how, and
where it stands. Entries are editable, since the state of a piece of work
changes as it progresses, and dated by the server so a project reads back
chronologically.

| Method | Path | Role |
| --- | --- | --- |
| GET | `/projects/{project}/journal` | member |
| POST | `/projects/{project}/journal` | editor |
| GET | `/journal/{entry}` | member |
| PATCH | `/journal/{entry}` | editor |
| POST | `/journal/{entry}/append` | editor |
| DELETE | `/journal/{entry}` | editor |

Only `title` is required; an entry may start as a stub and be filled in as the
work proceeds. `body` is markdown. `branch`, `pr` and `external_ref` anchor the
entry to the work, and an agent can fill them from git for free. `external_ref`
is a key in another tracker and is distinct from `ticket_id`, which points at a
folio ticket.

```bash
curl -X POST localhost:8090/api/folio/projects/welligence-web/journal \
  -H "Authorization: $TOKEN" -d '{
    "title":"GA4 pageview tracking restored on prod",
    "body":"## Problem\nPR #4484 deleted the gtag config call...",
    "branch":"release/r378-ga-pageview-fix","pr":"4873","external_ref":"XWWP-4420",
    "tags":["analytics","decision"]}'
```

`POST /journal/{entry}/append` adds a `section` to the body, separated by a blank
line, so recording later progress on the same work does not mean reading and
resending the whole entry.

```bash
curl -X POST localhost:8090/api/folio/journal/$ID/append -H "Authorization: $TOKEN" \
  -d '{"section":"## Ported to r379\nClean cherry-pick, no conflicts."}'
```

Filters: `q` (title and body), `branch`, `external_ref`, `ticket_id`,
`plan_id`, `tags`, `since`, `until` (RFC 3339), `limit`, `offset`.
Newest first.

`created_at` and `updated_at` come from the server clock, never the caller.
Editing an entry moves `updated_at` and leaves `created_at` alone.

## Docs

| Method | Path | Role |
| --- | --- | --- |
| GET | `/projects/{project}/docs` | member |
| POST | `/projects/{project}/docs` | editor |
| GET | `/projects/{project}/docs/{slug}` | member |
| GET | `/docs/{doc}` | member |
| PATCH | `/docs/{doc}` | editor |
| DELETE | `/docs/{doc}` | editor |

Filters: `ticket_id`, `tags`, `q`, `limit`, `offset`. The slug is derived from
the title when omitted, and is unique per project.

## Decisions

| Method | Path | Role |
| --- | --- | --- |
| GET | `/projects/{project}/decisions` | member |
| GET | `/projects/{project}/decisions/{number}` | member |
| GET | `/projects/{project}/decisions/{number}/versions` | member |
| PATCH | `/projects/{project}/decisions/{number}` | editor |
| POST | `/projects/{project}/decisions/{number}/status` | editor, and the ADR's creator |
| POST | `/projects/{project}/decisions/{number}/supersede` | editor |

A decision is an architecture decision record (ADR) in the MADR format. The
number is unique per project, and `ref` gives it as `ADR-0007`. Finishing an
interview creates a `proposed` ADR for each answered question marked durable.

Filters: `status`, `interview`, `q` (matches the title), `limit`, `offset`.

- PATCH takes `{"content": {...}}`, the whole content. Only a `proposed` ADR
  changes. Any other status gets a 409.
- POST `/status` takes `{"status": "accepted"}`, `rejected` or `deprecated`.
  Only the ADR's creator sends it. Accepting a replacement also marks the ADR
  it supersedes as `superseded`, in one transaction.
- POST `/supersede` creates a `proposed` copy of an accepted ADR, with the
  caller as its creator and `supersedes` set.
- Every change adds a version. `/versions` lists them oldest first, each with
  its status, full content, author and time.

## Knowledge

| Method | Path | Role |
| --- | --- | --- |
| GET | `/knowledge` | any signed-in user |
| POST | `/knowledge` | any signed-in user |
| GET | `/knowledge/{id-or-slug}` | any signed-in user |
| PATCH | `/knowledge/{knowledge}` | any signed-in user |
| DELETE | `/knowledge/{knowledge}` | any signed-in user |

Knowledge is durable, reusable notes: a tip, a snippet, a fix worth keeping.
It is the one resource with no project segment and no role, because it is not
scoped to a project at all. Every signed-in user reads and writes all of it.

Filters: `project`, `unattached`, `tags`, `q`, `limit`, `offset`. `q` matches
the title, body and the structured fields below.

A note can carry a bug writeup in optional fields: `symptom`, `errors` (an
array of verbatim error texts, since one cause surfaces as several messages,
at most 20 of up to 20000 characters, none blank), `cause`, `fix`,
`verification` and `source`. A snippet is the same record with these empty.
On PATCH an omitted field is left alone, an empty string clears a text field
and `"errors": []` clears the texts. Search indexes the error texts, so a
pasted error finds the note that holds it.

`project_id` is optional and records where a note was learned; it does not
restrict who may read it, and deleting a project detaches its notes rather
than destroying them. `created_by` is always set and never moves on edit, but
nothing filters by it. The slug namespace is global, so `/knowledge/{slug}`
resolves without a project. Tags are free-form strings on the record, not the
per-domain tag vocabulary the other resources use.

## Search

`GET /projects/{project}/search?q=FTS5&kind=doc,log&tags=&limit=&offset=`
`GET /search?q=FTS5&kind=&tags=&limit=&offset=`

Spans `log`, `doc`, `plan`, `ticket`, `resolution`, `adr` and `knowledge`;
omit `kind` for all of them. Hits match on title and body, so a decision
recorded weeks ago is findable by a phrase from it.

An `adr` hit matches on the title, the `ADR-0007` reference and every text in
the decision: context, outcome, reason, drivers, consequences and options.
Its `slug` is the decision number, which is what
`/projects/{project}/decisions/{number}` takes.

Results are ranked by relevance, with a title match weighted well above a body
match, each hit carrying a `snippet`, a `project_slug` and a `slug` where it
has one. A query with neither `q` nor `tags` is rejected: it would scan the
project. Without `q` there is nothing to rank, so those results are newest
first.

`/search` without a project spans every project the caller can read, ranked as
one result set. Knowledge answers both routes regardless of the project in
scope, since it belongs to none.

Matching is SQLite FTS5 over an index kept current by triggers. Query text is
never read as FTS5 syntax: every term is quoted and the terms are ANDed, so a
pasted error message full of quotes and parentheses comes back as results
rather than a parse error. The last term carries a prefix `*`, which is what
makes search-as-you-type work. The cost is that FTS5 operators (`OR`, `NEAR`,
globs) are literal terms instead.

## Shares

A share is a read-only link to one ticket or plan for someone without an
account. It never expires; revoking deletes it.

| Method | Path | Role |
| --- | --- | --- |
| GET | `/projects/{project}/shares` | member |
| POST | `/issues/{issue}/shares` | editor |
| POST | `/plans/{plan}/shares` | editor |
| DELETE | `/shares/{share}` | editor |

The POST body is `{"label": "..."}`, naming who the link is for. The response
carries the `token`.

The link itself is `GET /api/share/{token}`, outside `/api/folio` and with no
`Authorization` header. It answers `kind` (`issue` or `plan`), `label`, and
either `brief` (the ticket brief) or `plan` plus `tickets`. Account and project
IDs are blanked. An unknown and a revoked token both get 404.

```bash
curl -X POST localhost:8090/api/folio/issues/$ISSUE/shares \
  -H "Authorization: $TOKEN" -d '{"label":"vendor"}'   # -> {"token": "..."}

curl localhost:8090/api/share/$SHARE_TOKEN
```
