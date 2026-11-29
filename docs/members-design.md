# Members: accounts, onboarding and semester registrations

Design for the next semester's member tracking in the portal. Members create an account, fill in their profile and instruments, and register for the semester. Bureau reviews the registrations.

Rehearsal attendance and bulk emails will build on this later. They are out of scope here.

## Starting point

- Authentik's proxy outpost authenticates portal requests and sends the `X-App-UserId` (Authentik pk), `X-App-User`, `X-App-Email` and `X-App-Groups` headers ([`principal.rs`](../services/backend/src/auth/principal.rs)). The backend stores no users: `/users/me` echoes the headers.
- Authentik already handles sign-up ([`flows.yaml`](../deploy/infra/authentik/blueprints/flows.yaml)):
  - it asks for a username, name, email and password
  - it checks passwords against the strength rules and leaked-password lists
  - it confirms the email by a 30-minute link
  - it offers sign-up through Google
  - it provides password recovery and account deletion
- `people` only holds people credited on pieces (`piece_people`: arranger or conductor). They have no link to accounts.
- Roles come from the Authentik groups `Orga` (read), `Bureau` (edit) and `Devs`. A user in no group can open the portal and only sees their profile.
- The backend can already send mail (`lettre`, `APP_SMTP_*`, MailDev in dev).

## Principles

1. **Authentik holds credentials and groups, nothing else.** Names, contacts, instruments, consents and registrations live in the portal database. RGPD export and deletion then only concern one place we control.
2. **A person is not an account.** `people` is the lasting identity, used for piece credits and membership history. `users` is an Authentik account and its contact data. Past members, arrangers and conductors stay `people` without a `users` row, and deleting an account deletes the contact data but not the history.
3. **Authentik stays in charge of signing up.** We don't rebuild email confirmation, password rules, bot protection or the Google sign-up in the portal. Signing up on Authentik is three fields, and the portal then asks for everything else in a mandatory onboarding.

## Data model

```mermaid
erDiagram
    people ||--o| users : "has account"
    people ||--o{ piece_people : "credited"
    people ||--o{ person_instruments : plays
    people ||--o{ semester_registrations : registers
    users ||--o{ document_acceptances : accepts
    documents ||--o{ document_acceptances : ""
    instruments ||--o{ person_instruments : ""
    instruments ||--o{ semester_registration_instruments : ""
    semesters ||--o{ semester_registrations : ""
    semester_registrations ||--o{ semester_registration_instruments : "plays this semester"
```

### `people` (existing, unchanged)

`id`, `first_name`, `last_name`, `anonymous`, `display_name`. It stays the public identity, and a person's names are set at onboarding.

### `users` (new)

One row per Authentik account, synced from the Authentik API.

| Column | Type | Notes |
|---|---|---|
| `id` | serial PK | |
| `authentik_id` | int, unique, not null | Authentik user pk (`X-App-UserId`) |
| `person_id` | int, unique, nullable, FK `people` `ON DELETE RESTRICT` | Set when onboarding completes. Null means "not onboarded yet" |
| `username` | varchar(150) | Synced |
| `email` | varchar(254) | Synced, used for emails to members |
| `is_active` | bool | Synced. Inactive until the email is confirmed |
| `groups` | text[] | Synced. Used for listings and "email the Bureau", not for permission checks |
| `phone_number` | varchar(32), nullable | Required by onboarding |
| `emergency_contact_name` | varchar(128), nullable | Optional |
| `emergency_contact_phone` | varchar(32), nullable | Optional |
| `gender` | varchar(16), nullable, `CHECK` in the code-defined keys | Optional, see [Gender](#gender) |
| `photo_consent` | bool, nullable | Required yes/no at onboarding, editable later. Null means not answered |
| `onboarded_at` | timestamptz, nullable | |
| `synced_at` | timestamptz | Last sync from Authentik |
| `created_at` | timestamptz | |

`person_id` is nullable because the sync creates the row as soon as the Authentik account exists, before the user has filled in their names. In the end, every onboarded user has exactly one person.

### `instruments` (new)

| Column | Type | Notes |
|---|---|---|
| `id` | serial PK | |
| `name` | varchar(64), unique | "Violon", "Clarinette"… |
| `category` | enum `instrument_category`: `strings`, `woodwinds`, `brass`, `percussion`, `other` | `other` covers keyboards, harp, voice… |

Bureau manages the list in the portal, and the dev seed fills it.

### `person_instruments` (new)

`person_id` (FK, cascade), `instrument_id` (FK, restrict), PK on both. These are the instruments a person usually plays, used to pre-fill each semester registration.

### `documents` (new)

The privacy notice and the charter / internal rules, versioned.

| Column | Type | Notes |
|---|---|---|
| `id` | serial PK | |
| `kind` | enum `document_kind`: `privacy`, `charter` | |
| `version` | int | Unique with `kind` |
| `title` | varchar(128) | |
| `url` | text | The published text (e.g. on the showcase website or the Drive) |
| `published_at` | timestamptz | |

Bureau publishes a new version from the portal. The current document of a kind is its highest version.

### `document_acceptances` (new)

`user_id` (FK `users`, cascade), `document_id` (FK `documents`, restrict), `accepted_at`, PK (`user_id`, `document_id`).

A user has to accept the current version of every kind of document. Onboarding asks for them, and the portal asks again whenever Bureau publishes a new version.

### `semesters` (existing, new column)

`registrations_open` bool, default false. Bureau opens registrations for a semester. Several semesters may be open at once, for example at the end of a semester.

### `semester_registrations` (new)

| Column | Type | Notes |
|---|---|---|
| `id` | serial PK | |
| `semester_id` | FK `semesters` | |
| `person_id` | FK `people` | A person, not a user: it outlives account deletion, and Bureau can register people without an account |
| `status` | enum `registration_status`: `pending`, `accepted`, `rejected`, `waitlisted`, `withdrawn` | |
| `comment` | text, nullable | Message from the member, or a Bureau note |
| `created_at` | timestamptz | |
| `decided_at` | timestamptz, nullable | |
| `decided_by` | FK `users`, nullable, `ON DELETE SET NULL` | |

Unique on (`semester_id`, `person_id`). Returning members and newcomer applications use the same row. A newcomer is a person with no accepted registration in an earlier semester. Application-specific fields (level, motivation) come later.

### `semester_registration_instruments` (new)

`registration_id` (FK, cascade), `instrument_id` (FK, restrict), PK on both. This is what the person plays that semester, pre-filled from `person_instruments`. Attendance and emails per section will use it.

### Gender

The orchestra aims for parity, so we ask for gender, as an optional field. It is stored as a stable key defined in the code, with French labels in the portal only. Changing a label is a frontend change, and adding an option is a small backend change, with no data migration. "Prefer not to say" is always offered.

Provisional keys: `man`, `woman`, `other`, `undisclosed`. **The wording is to be decided with the VHSS team.** The current form asks "Homme" / "Minorités de genre", and "sexisé·e" was suggested.

## Authentik

### Service account

A blueprint (new `deploy/infra/authentik/blueprints/sync.yaml`) creates:

- a service-account user `portal-sync`
- a role that may only view users and groups, given to that account
- its API token, which the backend reads from `APP_AUTHENTIK_TOKEN` (with `APP_AUTHENTIK_URL`)

[`seed.yaml`](../services/dev/authentik/blueprints/seed.yaml) creates the same for `just dev-authentik`, with a fixed dev token.

### Sync

The backend pulls users from the Authentik API (`/api/v3/core/users/`) and upserts `users` by `authentik_id`, copying `username`, `email`, `is_active` and the group names. Three triggers:

1. **Webhook:** an Authentik notification rule matches `model_created`, `model_updated` and `model_deleted` events on `authentik_core.user`. Its webhook transport posts the user pk to `POST /hooks/authentik` on the backend. The backend doesn't trust the payload: it fetches that user from the API, and a 404 means the account was deleted.
2. **Periodic full sync:** a backend task (hourly) lists every user. It catches missed webhooks, and deletes the `users` rows whose Authentik account no longer exists.
3. **On-miss:** a request whose `X-App-UserId` has no `users` row fetches that user right away, so a brand-new account reaches onboarding without waiting.

```mermaid
sequenceDiagram
    participant A as Authentik
    participant B as Backend
    participant DB as Postgres
    A->>B: POST /hooks/authentik {pk} (shared secret)
    B->>A: GET /api/v3/core/users/{pk}/
    alt user exists
        A-->>B: user
        B->>DB: upsert users (username, email, is_active, groups)
    else 404
        B->>DB: delete user, anonymise person (see below)
    end
```

The webhook endpoint is not behind forward-auth. It checks a shared secret (`APP_AUTHENTIK_WEBHOOK_SECRET`) that Authentik sends in a header through a webhook mapping. This needs checking on Authentik 2026.8; if the mapping can't set headers, put the secret in a query parameter of the URL.

Permission checks keep using the `X-App-Groups` header of each request, so a group change applies immediately even before the sync.

**Staging** shares the production Authentik. To avoid copying members' data to staging:

- the staging backend only syncs members of the groups in `APP_AUTHENTIK_SYNC_GROUPS` (`Devs,Orga`), and ignores everyone else, even on-miss
- the notification rule only targets production

Production leaves that variable empty, meaning everyone.

**Fake-auth dev mode** (`just dev`) has no Authentik API. When `APP_AUTHENTIK_URL` is unset, the backend skips the webhook and the periodic sync, and the on-miss path creates the user from the headers.

### Redirect to the portal

After signing up or logging in without a target application, Authentik shows its app library: a page with a single card for members. Adding a redirect stage to the portal at the end of the `enrollment`, `source-enrollment` and `login` flows skips that page. The stage is bound with a policy "user is in no group", so Orga, Bureau and Devs still land where they were going (Grafana, Kopia, Workspace…). This needs checking with `just dev-authentik`, especially that it doesn't break the `?next` return of a forward-auth login.

The brand's "default application" isn't used: it only redirects *external* users, and making members external would take away their Authentik settings page (password change, account deletion).

## Flows

### Sign-up and onboarding

```mermaid
sequenceDiagram
    actor M as Member
    participant A as Authentik
    participant P as Portal
    participant B as Backend
    M->>A: Sign up (username, email, password) or Google
    A->>M: Confirmation email
    M->>A: Confirms, logged in
    A->>P: Redirect (no group)
    P->>B: GET /users/me
    B->>B: On-miss sync, users row without person
    B-->>P: onboarding required
    P->>M: Onboarding page
    M->>P: Names, phone, instruments, gender, emergency contact, photo consent, accept documents, register for the open semester
    P->>B: POST /users/me/onboarding
    B->>B: Create person, link user, store instruments and acceptances, create pending registration
    B->>M: (email to Bureau: new registration)
```

`/users/me` returns the synced user, their person, and what remains to do: onboarding not done, or documents not accepted. Until both are done, every portal page redirects to the onboarding or acceptance page.

The onboarding requires:

- first and last name
- phone
- at least one instrument
- a yes or no on photo/video consent
- acceptance of the current privacy notice and charter

It asks optionally for:

- display name and anonymous flag (already on `people`)
- emergency contact
- gender

If a semester has open registrations, it also offers to register for it, with the instruments pre-filled.

Members can then edit their profile, instruments and photo consent on the profile page. Their email and password stay in Authentik settings, which the profile page links to.

### Semester registration

1. Bureau opens registrations on a semester.
2. A member registers from the portal (at onboarding or later): instruments for this semester and an optional comment. The status is `pending`.
3. The backend emails the members of the Bureau group (synced `users.groups`).
4. Bureau sees the pending count on the registrations page and sets each registration to `accepted`, `rejected` or `waitlisted`.
5. A member can withdraw, and Bureau can mark them `withdrawn` (left during the semester). The row is kept as history.

Bureau can also add a registration directly (accepted) for any person, even one without an account.

### Merging people

Onboarding always creates a new person, so someone already credited as an arranger ends up as two people. Bureau merges person A into person B in one transaction:

- `piece_people`, `person_instruments` and `semester_registrations` of A move to B. Duplicates are merged: when both have a registration for the same semester, A's is dropped and B's kept.
- A's account, if any, gets linked to B.
- A is deleted.

The merge is refused if both A and B have an account.

### Account deletion and RGPD

The member deletes their account from Authentik settings (unenrollment flow). The webhook or the next periodic sync then:

1. deletes the `users` row: contact data, gender, consents and acceptances go with it
2. keeps the person if they are credited on a piece (public information)
3. otherwise anonymises the person: `first_name`/`last_name` replaced by a placeholder, `display_name` cleared, `anonymous = true`

Their semester registrations stay attached to the anonymous person, so past headcounts and parity stats remain right. Deleting an account from the portal is out of scope for now.

## Permissions

| Data | Member (no group) | Orga | Bureau |
|---|---|---|---|
| Own profile, instruments, consents, registrations | Read, edit | Read, edit | Read, edit |
| Members list, contacts, instruments, registrations | — | Read | Read, edit |
| Individual gender | Own only | — (counts per semester and section) | Read, edit |
| Review registrations, open registrations | — | — | Yes |
| Instruments list, documents | Read | Read | Edit |
| Merge people | — | — | Yes |

## Configuration

| Variable | Use |
|---|---|
| `APP_AUTHENTIK_URL` | Authentik API base URL. Unset in fake-auth mode, which disables the sync |
| `APP_AUTHENTIK_TOKEN` | The `portal-sync` service account's token |
| `APP_AUTHENTIK_WEBHOOK_SECRET` | Shared secret of the webhook |
| `APP_AUTHENTIK_SYNC_GROUPS` | Comma-separated groups to sync. Empty means everyone (production). `Devs,Orga` on staging |
| `APP_AUTHENTIK_SYNC_INTERVAL` | Periodic sync interval, default 1 hour |

These go in `deploy/sample.env`, `production.env`, `staging.env` and the dev compose file.

## Delivery

### Batch 1: accounts and onboarding

- Authentik: the service account and role, the notification rule and webhook, the redirect stage
- Backend:
  - migrations for `users`, `instruments`, `person_instruments`, `documents` and `document_acceptances`
  - Authentik API client and sync (webhook, periodic, on-miss)
  - `/users/me` with what remains to do; the onboarding, profile and document-acceptance endpoints
  - CRUD for instruments and documents
  - people merge; anonymisation on deletion
- Portal: the onboarding page and its redirect gate, the profile page, Bureau pages for instruments, documents and members, and the merge action
- Dev seeds: instruments, a privacy notice and a charter, an onboarded `membre`

### Batch 2: semester registrations

- `semesters.registrations_open`, `semester_registrations`, `semester_registration_instruments`
- Member registration (in onboarding and from the portal), withdrawal
- Bureau review page with the pending count; the email to Bureau on each new registration
- Parity counts per semester and section

### Later

- Rehearsal attendance
- Bulk emails to members (per semester, section, group)
- Newcomer application fields (level, motivation)
- Deleting an account from the portal

## Open points

- **Gender wording:** to settle with the VHSS team before batch 1 ships.
- **Webhook secret:** check that an Authentik 2026.8 webhook mapping can set a header, or fall back to a query parameter.
- **Redirect stage:** check it doesn't break a forward-auth login's return to the page that was asked for.
- **Webhook route:** decide how Authentik reaches `/hooks/authentik`: through Traefik without forward-auth, or over the internal Docker network.
- **Documents:** write the privacy notice (who sees what, retention, how to delete) and publish the charter before opening registrations.
