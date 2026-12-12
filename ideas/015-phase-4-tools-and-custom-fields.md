# 015: Phase 4, tools, tool types and custom fields: the plan

- **Status:** Accepted (built on 2026-12-12, [As built](#as-built-2026-12-12))
- **Date:** 2026-12-12
- **Related:** [011](011-roadmap.md#phase-4-tools-assets-tool-types-and-custom-fields), [014](014-phase-3-clients-and-api-conventions.md) (the patterns this phase copies), PHP log 007, 008, 015, 017

The clients' tools, which the PHP code calls assets, with the business's own tool types and custom fields. This record is the work list, with what the PHP code showed when read closely, and the choices left.

Already done in Phases 1 and 3:

- the `Asset`, `AssetType`, `AssetOwnerChange` and `CustomField` models;
- the asset's search-text hooks, and its `custom_fields` that read PHP's `[]` as empty;
- the template seeder;
- the list, permission and description patterns ([014](014-phase-3-clients-and-api-conventions.md#as-built-2026-12-12)).

## What gets built

**The tools API,** with the clients' order of checks (404, then 403, then 422):

| Endpoint | Permission | Answer |
|---|---|---|
| `GET /api/assets` | `assets.view` | a page of `AssetResource`s, with the owner and the type |
| `POST /api/assets` | `assets.create` | 201 `{"data": AssetResource}` |
| `GET /api/assets/{asset}` | `assets.view` | with the owner history, newest first |
| `PUT /api/assets/{asset}` | `assets.update` | a new `client_id` records an owner change, in the same transaction |
| `DELETE /api/assets/{asset}` | `assets.delete` | 204; archived, and work orders keep it |
| `GET /api/asset-types` | `assets.view` | every type in the business's order, archived ones included |
| `GET /api/asset-fields` | `assets.view` | the active fields in form order; `archived=1` adds the archived ones |

- **The list:**
  - `search`: each word must be in the tool's search text or its owner's, archived owners included;
  - `client_id`: one client's tools;
  - `sort`: `created_at`, `client` or `type`, each also with `-`, newest first by default. Owner and type names sort in the request's language, and `id` follows the same direction, as in PHP.
- **`AssetRequest`:**
  - `client_id`: a client that isn't archived;
  - `asset_type_id`: an active type, or the one the tool already has;
  - `brand`, `model` and `identifier` at most 100 characters, `notes` at most 5,000.
  - The field names come from `crm.asset`.
- **Custom-field values** are checked against the active fields of the chosen type, as `CustomField::rules()` did:
  - required or nullable;
  - `text` at most 255 characters, `number` numeric, `date` as `Y-m-d`, `checkbox` a boolean;
  - `select` one of the options, or the value the tool already has, which may be a choice removed since.

  Each field is named by its label in messages. Stored values are cast as PHP did: a number as a JSON number, a checkbox as `true` or `false`, the rest as text.
- **Saving the values:**
  - keys without an active field for the type are dropped;
  - values of archived fields, or of another type's fields, are kept;
  - a value that's cleared, or missing from a `PUT`, is removed.
- **`AssetResource`:**
  - the columns;
  - the owner as `{id, name}`, and the type as `AssetTypeResource`;
  - `custom_fields` as an object, `{}` when empty;
  - on a single tool, `owner_changes` as `from`, `to`, the user's name and the date.

The framework has no rules for `numeric`, `boolean` and Laravel's `date_format`. They become small rules in `support::validation`, like Phase 3's integer rules, with Laravel's messages.

**Tool types and fields in the settings (choice 1):**

| Endpoint | Permission | Does |
|---|---|---|
| `POST /api/asset-types` | `settings.manage` | adds a type, last in the list; 201 |
| `PUT /api/asset-types/{asset_type}` | `settings.manage` | renames, archives or restores it |
| `PUT /api/asset-types/order` | `settings.manage` | sets the order from a list of ids |
| `POST /api/asset-fields` | `settings.manage` | adds a field, last in the form; 201 |
| `PUT /api/asset-fields/{asset_field}` | `settings.manage` | changes the label, choices, type it applies to, required and searchable; archives or restores it |
| `PUT /api/asset-fields/order` | `settings.manage` | sets the order |

- **Unique names compared as search compares them** (`UniqueName`): "Бушилица", "Bušilica" and "busilica" are the same name. Applies to type names and field labels.
- **A field's key is made from its label once,** and never changes. For example, "Снага (W)" becomes `snaga_w`, with `_2` and so on when it's taken. Laravel's `Str::slug` rules are ported and tested against its output.
- **A field keeps its type on update,** whatever is sent, since values already entered might not fit another one.
- **A select field's choices:**
  - 1 to 50, each at most 100 characters;
  - distinct regardless of case;
  - trimmed.
- **Search follows the settings:** a renamed type, or a field that becomes searchable or is archived while searchable, rebuilds the search text of the tools it affects, archived tools included. Their `updated_at` stays (`ReindexAssets`).
- **Archiving keeps the first date** when a type or field is archived again (`Archivable`).
- **`Reorder`:** positions follow the order of the ids, in one transaction.
- **The update routes find only the right rows:**
  - `/asset-fields/{asset_field}` finds only a field of tools, otherwise a 404, as PHP's `abort_unless` did;
  - a binding wrapper, like `Active<T>`, does this for `/asset-types/{asset_type}` too.
- **`SettingsPolicy::manage`** is PHP's `manage-settings` gate.

**Also:**

- **The permission table** gains the PHP rows for tools: the five tool endpoints and `GET /api/asset-types`, plus `POST /api/asset-types` and `POST /api/asset-fields`.
- **The API description** gains the 13 operations above, with Scramble's operation ids (`assets.index`, `asset-types.order`, …) and schemas (`AssetResource`, `AssetRequest`, `AssetTypeResource`, `CustomFieldResource`, `CustomFieldType`, …). `make api-diff` must show no difference, or each is recorded.
- **`ReindexAssets`, `Reorder` and `Archivable`** live in `src/actions/` and `src/models/`, ready for Phase 6's locations and statuses.

## Choices to agree

1. **The tool settings in Phase 4 ★.**
   - Adding, renaming, archiving and ordering tool types and fields comes with the tools, as the roadmap's source list for Phase 4 has it (`AssetTypeController`, `AssetFieldController`, `ReindexAssets`, `UniqueName`).
   - `Reorder` and `Archivable` then come forward from Phase 6, which reuses them for locations and statuses. [011](011-roadmap.md)'s Phase 6 changes to say so.
   - The alternative follows Phase 6's list instead: only the two read endpoints now, and the settings parts with the rest of the settings.
2. **Field names in messages as stored ★.**
   - PHP named a custom field by its label as the business typed it. A Latin user who mistypes "Снага (W)" reads "Polje Снага (W) mora biti broj.", since the SPA converts labels only for display.
   - Ported as it is, and listed for after parity.
   - The alternative is to convert the label to the user's script now, a change from the PHP version.

## Tests

Ported from the PHP version:

- **`AssetTest`:**
  - a tool with the template's fields, stored with their types;
  - each field checked by its type;
  - a field the business made required;
  - no tool for an archived client;
  - search by serial number, model, owner and a searchable field.
- **`PermissionsTest`:** the tool rows, against every role.

New, since the PHP version tested these only through the screens:

- the owner history: a change of owner is recorded with the user, a save without one isn't, and it's listed newest first;
- dropped keys, kept values of archived and other types' fields, and a cleared value removed;
- a select keeps a choice removed since;
- the list's `client_id`, the three sorts in each language, and archived tools left out;
- a 404 for an archived tool, and an archived type refused for a new tool but kept by a tool that has it;
- the settings:
  - keys from labels, against `Str::slug`'s output;
  - names taken in the other script;
  - the type kept on update;
  - the order;
  - archiving and restoring;
  - search rebuilt after a rename or a searchable change;
- the 422 bodies of `AssetRequest` and `AssetFieldRequest` in Serbian, compared with the PHP validator's output.

## Done when

- **`make api-diff` shows no difference** for Phases 2 to 4, or each difference is recorded.
- **The tests pass,** with `make lint` and `make test`.
- **In the browser, at 390 px too:**
  - the tools list, search, sorting and filtering by client;
  - adding a tool with custom fields, and adding its owner from the form's client drawer;
  - editing, changing the owner, and the history;
  - archiving;
  - a client's tools on the client page;
  - the tool type and field settings, with the field drawer;
  - in Latin too.

  The tool drawer of the work order form waits for Phase 5.
- **This record gets an As built,** and [011](011-roadmap.md) its Phase 4 note.

## As built (2026-12-12)

Everything above. Both choices went as recommended.

**Where it is:**

- **The handlers:** `src/http/handlers/crm/assets.rs`, `asset_types.rs` and `asset_fields.rs`, with their filters and requests. The routes are in `src/routes/api/crm.rs`, with each `order` route before its `{…}` one.
- **The resources:**
  - `AssetResource` and `AssetTypeResource` in `src/http/resources/crm/`;
  - `CustomFieldResource` in `src/http/resources/core/`, where PHP had it.
- **The policies:** `AssetPolicy`, and `SettingsPolicy::manage` for PHP's `manage-settings` gate.
- **The models:**
  - `CustomField::for_assets`, `searchable_keys`, `rules`, `cast` and `key_for`;
  - `AssetField`, the binding that finds only a field of tools;
  - `archivable::archived_at`;
  - `Asset::compose_search_text`, which the hooks and the reindex share.
- **The actions:** `reorder` and `last_position` in `src/actions/core/`, and `reindex_assets` in `src/actions/crm/`, ready for Phase 6.
- **Validation:**
  - `support::validation` gains `numeric`, `boolean`, `date`, `string`, `exists`, `min_items`, `max_items`, `unique_name`, `distinct` and `distinct_ignoring_case`;
  - `support::slug` is Laravel's `Str::slug`.

**Checked:**

- **`make api-diff`: all 56 blocks match**, Phase 3's 28 and Phase 4's 28: 8 paths, 13 operations and 7 schemas.
- **Tests:**
  - `tests/assets.rs` (10) ports `AssetTest` with the new cases;
  - `tests/asset_settings.rs` (9) covers the settings;
  - the permission table was meant to gain the 7 tool rows. Only its setup did, which went unnoticed until Phase 6 added them ([017](017-phase-6-settings-and-users.md#as-built-2026-12-12));
  - `CustomField` and `lang` have new unit tests.

  The 422 bodies of the three forms are compared with the PHP validator's output. It ran from the PHP repository, read-only, against `php_reference` for the template's fields. 95 Rust tests and the 40 Vitest specs pass, and clippy and rustfmt are clean.
- **In Chrome at 390 px, as the imported `admin`:**
  - the tools list (110), search, sorting by owner;
  - a new tool whose owner was added in the form's client drawer, with its custom fields;
  - a change of owner, shown in the history;
  - archiving;
  - a client's tools on the client page;
  - a new type, and a new field from the field drawer;
  - the list in Latin;
  - no sideways scroll.

  The tool page's work orders and the dashboard answer 404 until Phase 5.

**What reading the PHP version closely showed:**

- **Scramble described a tool as `AssetResource & Record<string, never>`,** because of its `whenLoaded` relations, in lists and single answers alike.
  - The Angular code compiled against that, so the Rust description repeats it.
  - Responses refer to their record through a small `Described` trait. Most records are a plain reference; the tool's is joined with an empty object.
- **The update paths' parameters are camelCase in the types** (`{assetType}`, `{assetField}`), as Scramble wrote them. The routes keep `{asset_type}` and `{asset_field}`, which the bindings use.
- **A translation key may hold a dot,** as `crm.custom_field`'s `options.*` does. `lang` tries the rest of the path as one key first, as Laravel's arrays allowed.
- **`Reorder` also sets `updated_at`,** as Eloquent's query update did.
- **A new field's position counts every custom field,** as `Reorder::last` did, not only the fields of tools.

**Different from the PHP version:**

- **A value of the wrong JSON type gets the framework's English message,** as recorded in [007](007-languages.md#as-built-2026-12-12). For example, `required: "1"` where a boolean is expected, or a number in place of an option's text. The SPA sends the right types.
- **The fields of a 422 body can come in another order,** with a list's items after the other fields. The first message, which the summary repeats, is the same.

**Left for later:**

- The work order form's tool drawer, and a tool's work orders: Phase 5.
- Converting custom-field labels to the user's script in messages (choice 2): after parity, in [011](011-roadmap.md#after-parity).
