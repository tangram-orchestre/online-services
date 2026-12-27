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

1. **Authentik holds credentials and groups, nothing else.** Names, contacts, instruments, document answers and registrations live in the portal database. RGPD export and deletion then only concern one place we control.
2. **A person is not an account.** `people` is the lasting identity, used for piece credits and membership history. `users` is an Authentik account and its contact data. Past members, arrangers and conductors stay `people` without a `users` row. Deleting an account deletes the contact data but keeps the history, unless the member asks to remove everything.
3. **Authentik stays in charge of signing up.** We don't rebuild email confirmation, password rules, bot protection or the Google sign-up in the portal. The portal asks for everything else in a mandatory onboarding.
4. **What is agreed to is agreed to for a semester.** Document answers belong to a semester registration and point to the exact text that was shown.

## Data model

```mermaid
erDiagram
    people ||--o| users : "has account"
    people ||--o{ piece_people : "credited"
    people ||--o{ person_instruments : plays
    people ||--o{ semester_registrations : registers
    instruments ||--o{ person_instruments : ""
    instruments ||--o{ semester_registration_instruments : ""
    semesters ||--o{ semester_registrations : ""
    semester_registrations ||--o{ semester_registration_instruments : "plays this semester"
    semester_registrations ||--o{ document_answers : answers
    documents ||--o{ document_answers : ""
```

### `people` (existing, new column)

`id`, `first_name`, `last_name`, `anonymous`, `display_name`. It stays the public identity, and a person's names are set at onboarding.

New column: `is_cis_man` bool, nullable. Null means "never answered". See [Gender](#gender).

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
| `erase_on_deletion` | bool, default false | The "remove everything" box, see [Account deletion](#account-deletion-and-rgpd) |
| `onboarded_at` | timestamptz, nullable | |
| `synced_at` | timestamptz | Last sync from Authentik |
| `created_at` | timestamptz | |

`person_id` is nullable because the sync creates the row as soon as the Authentik account exists, before the user has filled in their names. In the end, every onboarded user has exactly one person.

### `instruments` (new)

| Column | Type | Notes |
|---|---|---|
| `id` | serial PK | |
| `name` | varchar(64), unique | "Violon", "Clarinette"… |
| `category` | enum `instrument_category`: `strings`, `woodwinds`, `brass`, `percussion`, `other` | The section. `other` covers keyboards, harp, voice… |

The migration creates a starting list, which Bureau then manages in the portal.

### `person_instruments` (new)

`person_id` (FK, cascade), `instrument_id` (FK, restrict), PK on both, and `is_main` bool. These are the instruments a person usually plays, used to pre-fill each semester registration. Exactly one is the main one.

### `documents` (new)

We own the texts, so what a member agreed to can't change behind a link. The charter and the photo document are written by Bureau. The privacy notice describes what the online services do with data, so it is committed with the code and changes in the same commit as the behaviour it describes.

| Column | Type | Notes |
|---|---|---|
| `id` | serial PK | |
| `kind` | enum `document_kind`: `privacy`, `charter`, `photo` | |
| `version` | int | Unique with `kind` |
| `body` | text | Markdown. No title: the kind names the document |
| `published_at` | timestamptz, nullable | Null means draft |

- **Charter and photo:** Bureau writes a draft in the portal with Nuxt UI's `UEditor`, in Markdown, then publishes it. There is at most one draft per kind.
- **Privacy notice:** a Markdown file in the backend (`services/backend/documents/privacy.md`), built into the binary. At startup, the backend publishes it as a new version if it differs from the current one. It can't be edited in the portal. Answers can then point to its exact version like the others.
- A published document can't be edited or deleted. Any change is a new version, and old versions stay readable.
- The current document of a kind is its highest published version.
- The kinds are fixed in the code, along with the answers each one allows (see below).
- The privacy notice is public, with its past versions, on a page of the showcase website, so people can read it before giving their email. The charter and photo documents are only visible in the portal.

### `document_answers` (new)

| Column | Type | Notes |
|---|---|---|
| `id` | serial PK | |
| `registration_id` | FK `semester_registrations`, cascade | |
| `document_id` | FK `documents`, restrict | The exact version shown |
| `answer` | enum `document_answer`: `accepted`, `wide_shots_only`, `refused` | `privacy` and `charter` only allow `accepted` |
| `answered_at` | timestamptz | |

The photo document has three answers, with nothing preselected. Consent to photos is only valid if it can be refused, so none of them blocks the registration:

| Answer | In the portal |
|---|---|
| `accepted` | Plans larges et plans serrés |
| `wide_shots_only` | Plans larges uniquement |
| `refused` | Pas du tout |

- Every registration answers the current version of the three documents, even when the text hasn't changed since the previous semester.
- A version published later applies to later registrations only. Nobody is asked again during a semester.
- Members can change their photo answer at any time. Each change adds a row, on the document version of their registration, and the latest row applies. The history shows what was allowed when a photo was taken.
- Restricting the answer later doesn't remove photos already published. The page says to contact Bureau for that.
- The members list shows the current photo answer and can be filtered by it, so whoever takes or publishes photos knows who to leave out.

### `semesters` (existing, new column)

`registrations_open` bool, default false. Bureau opens registrations for a semester, once all three documents have a published version. Several semesters may be open at once, for example at the end of a semester.

### `semester_registrations` (new)

| Column | Type | Notes |
|---|---|---|
| `id` | serial PK | |
| `semester_id` | FK `semesters` | |
| `person_id` | FK `people` | A person, not a user: it outlives account deletion, and Bureau can register people without an account |
| `status` | enum `registration_status`: `pending`, `accepted`, `rejected`, `waitlisted`, `withdrawn` | What the member sees |
| `draft_decision` | `registration_status`, nullable, `CHECK` in `accepted`, `rejected`, `waitlisted` | Bureau's decision, not sent yet. Never returned to the member |
| `comment` | text, nullable | Message from the member, or a Bureau note |
| `created_at` | timestamptz | |
| `decided_at` | timestamptz, nullable | When the decision was sent |
| `decided_by` | FK `users`, nullable, `ON DELETE SET NULL` | |

Unique on (`semester_id`, `person_id`). Returning members and newcomer applications use the same row. A newcomer is a person with no accepted registration in an earlier semester. Application-specific fields (level, motivation) come later.

### `semester_registration_instruments` (new)

`registration_id` (FK, cascade), `instrument_id` (FK, restrict), PK on both, and `is_main` bool. This is what the person plays that semester, pre-filled from `person_instruments`. Attendance and emails per section will use it.

Someone may play several instruments in a semester, such as a flute player who takes the piccolo on some pieces. A registration has exactly one main instrument, and any number of others:

- The main instrument gives the person's section, so everyone is counted once in headcounts and parity figures.
- The others are shown next to it ("Flûte, aussi Piccolo"), and filtering by instrument finds them too, so Bureau sees who can cover a part.
- A partial unique index allows one main instrument at most, and the endpoints require one.

Which piece each instrument is played on isn't recorded for now, see [Later](#later).

### Gender

We ask for gender for two purposes, both stated next to the question: following parity in the whole orchestra, and aiming for parity among conductors.

> Je m'identifie comme homme cis
>
> ○ Oui
> ○ Non, ou je préfère ne pas répondre

- An answer is required and nothing is preselected, but nobody has to disclose anything. It is stored as one boolean, `people.is_cis_man`.
- Only the current answer is kept, on the person. Changing it updates past figures too, and leaves no trace of the change.
- Only the person can answer. Bureau can read the answer but not edit it, and the form says that Bureau sees it.
- Orga sees neither the answers nor the parity figures.

Parity figures count cis men, others and unknown (never answered):

- per semester, for the whole orchestra and per section, on accepted registrations. The section is the one of the main instrument.
- per semester, for conductors, from the conductor credits of the semester's pieces.

**Legal basis, from our own reading and not legal advice:** aiming for parity is allowed. Article [225-3 4° of the Code pénal](https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000043895868) exempts distinctions based on sex in access to goods and services when justified by promoting equality or by freedom of association. Under the RGPD, we treat the answer as sensitive data.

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
2. **Periodic full sync:** a backend task (hourly) lists every user. It catches missed webhooks, and handles the `users` rows whose Authentik account no longer exists as deleted accounts.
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
        B->>DB: delete the account's data (see below)
    end
```

**Route:** Authentik calls `http://backend-production:3000/hooks/authentik` over the internal Docker network. Everything runs on one host, and there is no plan to change that. The `backend-${APP_ENV}` alias only exists on the private `apps` network today, which Authentik isn't on, so the backend also gets it on the shared `services` network. The plain `backend` name can't be used there: production and staging both have it.

**Secret:** the endpoint checks `APP_AUTHENTIK_WEBHOOK_SECRET`, which Authentik 2026.8 sends in a header through the transport's `webhook_mapping_headers`. It is needed even on the internal network, because any logged-in member can also reach `/hooks` through the portal's `/api`.

Permission checks keep using the `X-App-Groups` header of each request, so a group change applies immediately even before the sync.

**Staging** shares the production Authentik. To avoid copying members' data to staging:

- the staging backend only syncs members of the groups in `APP_AUTHENTIK_SYNC_GROUPS` (`Devs,Orga`), and ignores everyone else, even on-miss
- the notification rule only targets production

Production leaves that variable empty, meaning everyone.

**Fake-auth dev mode** (`just dev`) has no Authentik API. When `APP_AUTHENTIK_URL` is unset, the backend skips the webhook and the periodic sync, and the on-miss path creates the user from the headers.

### Redirect to the portal

After signing up or logging in without a target application, Authentik shows its app library: a page with a single card for members. Adding a redirect stage to the portal at the end of the `enrollment`, `source-enrollment` and `login` flows skips that page. The stage is bound with a policy "user is in no group", so Orga, Bureau and Devs still land where they were going (Grafana, Kopia, Workspace…). This needs checking with `just dev-authentik`, especially that it doesn't break the `?next` return of a forward-auth login.

The brand's "default application" isn't used: it only redirects *external* users, and making members external would take away their Authentik settings page (password change).

## Flows

### Sign-up and onboarding

```mermaid
sequenceDiagram
    actor M as Member
    participant A as Authentik
    participant P as Portal
    participant B as Backend
    M->>A: Sign up (username, name, email, password) or Google
    A->>M: Confirmation email
    M->>A: Confirms, logged in
    A->>P: Redirect (no group)
    P->>B: GET /users/me
    B->>B: On-miss sync, users row without person
    B-->>P: onboarding required
    P->>M: Onboarding page
    M->>P: Names, phone, instruments, gender, emergency contact
    P->>B: POST /users/me/onboarding
    B->>B: Create person, link user, store instruments
    P->>M: Offer to register for the open semester
```

`/users/me` returns the synced user, their person, and whether onboarding is done. Until it is, every portal page redirects to the onboarding page.

The onboarding requires:

- first and last name
- phone
- a main instrument, and any others they play
- an answer to the [gender](#gender) question

It asks optionally for:

- display name and anonymous flag (already on `people`)
- emergency contact

The Authentik sign-up page and the onboarding page link to the privacy notice. Nothing has to be accepted there: documents are answered when registering for a semester. If a semester has open registrations, the end of the onboarding leads to its registration form.

Members can then edit their profile and instruments on the profile page. Their email and password stay in Authentik settings, which the profile page links to.

### Semester registration

1. Bureau opens registrations on a semester.
2. A member registers from the portal: their main instrument and any others for this semester, answers to the three documents and an optional comment. The form also shows their phone, emergency contact and gender answer to confirm or correct. Those are saved on their profile, with no copy per semester. The status is `pending`.
3. The backend emails the members of the Bureau group (synced `users.groups`).
4. Bureau sees the pending count on the registrations page and prepares a decision for each registration: accept, reject or waitlist. Members still see their previous status, so Bureau can balance the sections and change its mind.
5. Bureau clicks "Send decisions". Each prepared decision becomes the status, and the member is emailed.

A member can edit their registration while it is `pending` or `waitlisted`. Once accepted, they can only withdraw or change their photo answer, and Bureau makes any other change. Bureau can also mark someone `withdrawn` (left during the semester). The row is kept as history, and withdrawing drops any unsent decision.

Someone who withdrew can register again while registrations are open. This reuses the same row, which goes back to `pending`.

**People without an account:** Bureau can register any person directly as accepted. Bureau doesn't answer for them, so their document answers and gender are flagged as missing. A missing photo answer counts as a refusal. If they get an account later and Bureau merges the two people, the portal asks them to complete the answers.

### Merging people

Onboarding always creates a new person, so someone already credited as an arranger ends up as two people. Bureau merges person A into person B in one transaction:

- `piece_people`, `person_instruments` and `semester_registrations` of A move to B. Duplicates are merged: when both have a registration for the same semester, A's is dropped and B's kept. B's main instrument stays the main one, if B has any.
- B's gender answer is kept, or A's if B has none.
- A's account, if any, gets linked to B.
- A is deleted.

The merge is refused if both A and B have an account.

### Account deletion and RGPD

Deletion starts from the portal, because Authentik's deletion event can't carry a choice made by the member:

1. The profile page has a "Delete my account" section, with an unticked box to also remove everything. It says what is kept without the box, and warns people credited on pieces that ticking it removes their name from them. The onboarding page links to it too, for people who change their mind before finishing.
2. The portal saves the choice in `users.erase_on_deletion`, then redirects to Authentik's deletion flow. The backend never needs the right to delete Authentik users.
3. Authentik deletes the account, and the webhook or the next periodic sync applies the choice.

If the member stops halfway, the page still shows their saved choice and they can change it. The delete button is removed from Authentik settings (the brand's `flow_unenrollment`), so the choice isn't bypassed. An account deleted any other way, for example by an administrator, follows the saved choice, which is to keep the history unless the member said otherwise.

| Data | Default | "Remove everything" |
|---|---|---|
| `users` row: email, phone, emergency contact | Deleted | Deleted |
| Comments on registrations | Deleted | Deleted |
| First name, last name, display name | Kept | Replaced by a placeholder, `anonymous = true` |
| Credits on pieces | Kept | Point to the placeholder |
| Registrations and instruments played | Kept | Kept on the placeholder, so headcounts stay right |
| Document answers | Kept, as evidence | Deleted |
| Gender answer | Kept | Deleted, counts as unknown |

The gender answer isn't kept on the placeholder because an old concert programme can reveal who conducted a piece.

Bureau can apply "remove everything" to a person without an account, for someone who asks later. Backups hold the deleted data until they expire. The privacy notice explains all of this.

## Permissions

| Data | Member (no group) | Orga | Bureau |
|---|---|---|---|
| Own profile, instruments, gender, registrations, document answers | Read, edit | Read, edit | Read, edit |
| Members list, contacts, instruments, registrations | — | Read | Read, edit |
| Other people's document answers | — | Read | Read |
| Other people's gender | — | — | Read |
| Parity figures | — | — | Read |
| Decisions not sent yet | — | — | Read, edit |
| Open registrations, send decisions | — | — | Yes |
| Instruments list, published documents | Read | Read | Edit the list, publish new versions of the charter and photo document |
| Merge people, remove everything about a person | — | — | Yes |

## Configuration

| Variable | Use |
|---|---|
| `APP_AUTHENTIK_URL` | Authentik API base URL. Unset in fake-auth mode, which disables the sync |
| `APP_AUTHENTIK_TOKEN` | The `portal-sync` service account's token |
| `APP_AUTHENTIK_WEBHOOK_SECRET` | Shared secret of the webhook |
| `APP_AUTHENTIK_SYNC_GROUPS` | Comma-separated groups to sync. Empty means everyone (production). `Devs,Orga` on staging |
| `APP_AUTHENTIK_SYNC_INTERVAL` | Periodic sync interval, default 1 hour |

These go in `deploy/sample.env`, `production.env`, `staging.env` and the dev compose file.

## End-to-end test

The project has no tests today. Signing up crosses Authentik, the portal and the backend, and breaking it would silently keep new members out, so this path gets one.

`just e2e` runs a Playwright test in a container, like `just screenshot`, against the `just dev-authentik` stack: the real Authentik with the production blueprints, the portal, the backend and MailDev. Only the Google sign-up isn't covered.

It follows one new member, with a unique username and email on each run:

1. Signs up on Authentik, with the real form.
2. Opens the confirmation link from the email received by MailDev.
3. Lands on the portal's onboarding and completes it.
4. Registers for a semester that the seeded `bureau` user has just opened, answering the three documents, with "Plans larges uniquement" for photos.
5. `bureau` finds the registration, accepts it and sends the decisions. The member still sees "pending" before that, and "accepted" after.
6. The member receives the decision email.
7. Deletes their account with "remove everything" ticked. The person is now a placeholder, the registration still counts, and logging in no longer works.

Step 7 also cleans up after the test, and the semester it opened is closed again. The test needs internet access, since Authentik checks new passwords against a leaked-password service.

It is run locally before deploying a change to sign-up, onboarding, registration or the Authentik version. It doesn't run in CI for now: starting the whole stack there would slow down every deploy.

## Later

- Rehearsal attendance
- Bulk emails to members (per semester, section, group)
- Newcomer application fields (level, motivation)
- Who plays what on each piece (the piccolo on one piece, the flute on the others)

## Open points

- **Privacy notice:** drafted in milestone 3 (who sees what, purposes, what is kept, how to have it removed), and read by Bureau before milestone 12.
- **Charter and photo document:** Bureau writes them before opening registrations. The photo document explains what counts as a wide shot and a close-up.
- **Gender wording:** confirm the question's wording with the VHSS team before milestone 12.
- **Redirect stage:** check it doesn't break a forward-auth login's return to the page that was asked for (milestone 12).
- **Deletion flow:** check it can still be opened by its URL once removed from the brand (milestone 9).

## Milestones

Work stops after each milestone for a review, and the next one only starts once it is approved and committed. A milestone does one thing, can be deployed alone, and comes with its own migration, dev seeds and screenshots of the pages it changes. If one turns out too big to review comfortably, it is split, backend first and portal second.

Milestones that change what we do with data also update the privacy notice.

Nothing is forced on members before milestone 12, and Bureau doesn't open a semester before milestone 16 is done.

### Part 1: accounts and onboarding

| # | Milestone | What to review | Needs |
|---|---|---|---|
| 1 | **Instruments** | `instruments` table, its endpoints, the Bureau page | — |
| 2 | **Documents** | `documents` table, draft and publish endpoints, the Bureau page with the Markdown editor | — |
| 3 | **Privacy notice** | The text, its publication at startup, public endpoint, the showcase website page | 2 |
| 4 | **Users table** | `users` table with the username and email, created and refreshed from the request headers by `/users/me`. The milestones that use the other columns add them. No Authentik API yet | — |
| 5 | **Authentik sync** | `is_active`, `groups` and `synced_at`, service account blueprint, API client, on-miss and periodic sync, staging group filter. Removes `users` rows of deleted accounts | 4 |
| 6 | **Authentik webhook** | Notification rule blueprint, `/hooks/authentik` with its secret, the network alias | 5 |
| 7 | **Profile and onboarding, backend** | `person_instruments`, `people.is_cis_man`, onboarding and profile endpoints | 1, 4 |
| 8 | **Profile and onboarding, portal** | Onboarding page and profile page, reachable but not mandatory | 3, 7 |
| 9 | **Account deletion** | The choice on the profile page, "remove everything", the Bureau action, the Authentik button removed | 6, 8 |
| 10 | **Members and merge** | Members list for Orga and Bureau, merge action | 7 |
| 11 | **End-to-end test, account** | `just e2e`: sign-up, confirmation email, onboarding, account deletion | 9 |
| 12 | **Switch on** | Onboarding made mandatory, redirect from Authentik to the portal, link to the privacy notice on the sign-up page. The test now relies on the redirect | 1–11 |

### Part 2: semester registrations

| # | Milestone | What to review | Needs |
|---|---|---|---|
| 13 | **Registrations, backend** | `semester_registrations`, its instruments and `document_answers`, opening a semester, endpoints to register, edit, withdraw and change the photo answer. Merge and account deletion extended to these tables | 3, 9, 10 |
| 14 | **Registrations, member pages** | Registration form with the three documents, own registration, the step after onboarding | 8, 13 |
| 15 | **Review** | Bureau page with the pending count, prepared decisions, "Send decisions", emails to Bureau and to members. Photo answer in the members list | 13 |
| 16 | **End-to-end test, registration** | The test extended to the semester registration, its review and the decision email | 11, 14, 15 |
| 17 | **People without an account** | Bureau registers someone directly, missing answers flagged, completed after a merge | 14, 15 |
| 18 | **Parity figures** | Bureau page with the figures for the orchestra, per section and for conductors | 7, 13 |
