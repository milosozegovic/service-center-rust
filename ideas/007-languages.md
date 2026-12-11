# 007: Languages on the server: translations, validation messages, documents

- **Status:** Proposed. Spike S5 confirmed option a for validation messages ([As built](#as-built-2026-12-08)); Phase 2 built the `lang` module and the helpers ([As built](#as-built-2026-12-12)).
- **Date:** 2026-12-07
- **Related:** [002](002-architecture.md), [006](006-auth-and-permissions.md), [008](008-documents-pdf.md), PHP log 006, 014, 021

The language rules don't change (PHP log 006):

- Serbian, written once in Cyrillic, with Latin derived from it;
- English translated but offered only when `APP_LANGUAGES` lists it;
- a language per user, falling back to the installation's default;
- documents in the business's language, whoever prints them;
- times in `BUSINESS_TIMEZONE`.

The Angular side is untouched: Transloco, `sr-Cyrl.json` and `en.json`, Latin derived when loading.

The server side needs work. Laravel Rust has no translation system: its validation messages are built-in English strings, and nothing in it knows about a request's language. The PHP version relied on Laravel's `lang/` files, laravel-lang's Serbian messages (with five corrections of ours) and `App::setLocale()`.

## Language codes

One spelling everywhere: **`sr-Cyrl`, `sr-Latn`, `en`**, the SPA's codes. The PHP version used Laravel's `sr_Cyrl` on the server and converted at the edge. Now `APP_LOCALE=sr-Cyrl`, `users.language` keeps the values it already has (`sr-Cyrl`, …), and `Language` is one enum.

## The `lang` module

`src/support/lang.rs`, small and of our own:

- **Files:** `lang/sr-Cyrl/*.json` and `lang/en/*.json`, compiled into the binary. They're ported from the PHP version's `lang/` folder, by domain:
  - `auth`, `validation`, `errors`, `documents`;
  - `core`, `crm`, `work`, `inventory`: field names and the domain's own messages;
  - the Serbian validation messages from laravel-lang, with the PHP version's five corrections already in (`in`, `date_format`, `digits`, `enum`, `boolean`).
- **Latin is derived** when the files load, by converting every Cyrillic string with `support::serbian_latin`. It follows the same rules as the SPA's `cyrillic-to-latin.ts` (Љ, Њ and Џ as `LJ`/`Lj`, `NJ`/`Nj`, `DŽ`/`Dž`; placeholders untouched), so there's no generated file to keep in step. A test runs the converter on the same cases as the SPA's spec.
- **Lookup:** `t("crm.attributes.tax_number")`, with Laravel's placeholders (`:attribute`, `:Attribute`, `:max`, …).
- **Plurals:** Serbian has three forms (one, few, other) for counts such as "(и још :count грешака)", so there's a plural rule per language.
- **A missing key** falls back to Cyrillic, as in the SPA, and is reported in debug builds.

## The request's language

- **The `set_language` middleware** (on the `web` group) picks:
  - the signed-in user's `language`, when the installation still offers it;
  - otherwise `APP_LOCALE`.

  It stores the choice for the rest of the request (a Tokio task-local), where `t()`, the validation messages, the sort collation and the shell's config read it.
- **The default stays separate from the request's language,** so documents and the template seeder use the business's language, not the user's. The PHP version once mixed the two up (PHP log 021).
- **Sorting** uses the ICU collation of the request's language, as `App\Support\Collation` did: `sr-Cyrl-x-icu`, `sr-Latn-x-icu`, or `und-x-icu`.

## Validation messages in the user's language

The 422 body must read "Поље ЈИБ мора садржати 13 цифара." for a Cyrillic user and "The tax number field must be 13 digits." for an English one, with the field name from the domain's file. Laravel Rust gives every rule an English message with the field's name filled in, and lets a rule's message be replaced with a fixed string. It has no per-request language.

**What its source shows** (`laravel/rust-framework` at `73866f4`):

- **There's no translation support at all.** The framework's own notes list translation catalogs as future work.
- **The validation error keeps only the rendered strings,** so an error hook can't tell which rule failed or with what parameters.
- **But a rule's message (`.message(…)`) and a field's label (`.label(…)`) take any `String` at runtime.** Rules can also be built at runtime, in a `ValidatesRequest::rules()` function instead of the `#[validate]` attribute. The placeholders are Laravel's (`:attribute`, `:max`, `:digits`, …), the same ones laravel-lang's Serbian messages use.

Options, for spike S5:

- **a) The framework's validation, given our messages at runtime ★.**
  - Input structs build their rules in `rules()`, through small helpers of ours (`v::required()`, `v::max_length(255)`, `v::digits(13)`, …). Each helper is the framework's rule with `.message(t("validation.digits"))` already attached. Each field gets `.label(t("crm.attributes.tax_number"))`.
  - Both are looked up in the request's language when the rules are built, and the framework fills in the placeholders.
  - One error renderer for validation errors rebuilds the summary line, "(и још 2 грешке)", in the same language, since the framework writes it in English.
  - The framework keeps the validating, the 422 shape and the handler extractors; we supply the words.
- **b) A validation step of our own,** if a) falls short (for example, if some rule can't take a runtime message).
  - Handlers deserialize the body into a struct, and `support::validation` checks it.
  - It covers the rules the app uses:
    - `required`, `nullable`, `string` with lengths;
    - `integer`, `numeric` with decimals;
    - `boolean`, `date` (`Y-m-d`), `email`;
    - `in`/enum, `digits`, `regex`;
    - `array` with items, `confirmed`, `current_password`;
    - `exists`, plus the app's own rules: unique names compared across scripts, custom fields, the last active owner or location, and similar.
  - It produces translated messages and Laravel's 422 shape, `"… (and N more errors)"` included.
  - It's more code, but it's ours to shape. The PHP version already kept its dynamic rules (custom fields, the installation's languages) out of the request classes, in closures.
- c) English messages from the framework, translated back by matching their text. Rejected: fragile, and it breaks whenever the framework rewords a message.

**Preference:** a). b) is the fallback. Either way the shape the SPA reads is the same, and the PHP version's validation tests, which check messages in each language, decide whether it works.

## Documents and error pages

- **Error and maintenance pages** (MiniJinja views) get a `t()` function bound to the business's language, as Laravel's error pages were in Serbian.
- **PDFs** get their texts and formatted values from Rust ([008](008-documents-pdf.md)):
  - Dates: `14.10.2026. 09:35` in Serbian, in `BUSINESS_TIMEZONE`.
  - Amounts: `1.234,56 KM` (`КМ` in Cyrillic, as CLDR has it); English as the PHP version printed it.
  - Number fields: shown without grouping (`2200 W`), as the SPA shows them.

  These are small functions with tests copied from the PHP version's outputs. A full CLDR library (ICU4X) is an option if more languages come, and isn't needed for three.

## Search across scripts

`support::search_text` ports `App\Support\SearchText` with the same rules (PHP log 014):

- lowercase, Cyrillic to Latin, diacritics removed;
- `dj` becomes `d`;
- punctuation dropped;
- phone numbers as digits.

The PHP unit tests become its tests: "petrovic", "Петровић", "djordje" and "đorđe" all find "Ђорђе Петровић".

## As built (2026-12-08)

Spike S5 ([011](011-roadmap.md#phase-0-as-built-2026-12-08)) confirmed **option a**:

- `ValidatesRequest::rules` gets the request, so it can choose the language.
- Rules added there take a message and a label built at runtime (`Rule::required().message(..)`, `rules.label("name", ..)`). The `:attribute` and `:max` placeholders are filled in as before.
- A renderer registered for `InvalidInput` rebuilds the 422 `message` with the Serbian "(и још N грешака)". `InvalidInput::errors()` gives it the field messages.
- A Serbian request got `{"message":"Поље назив мора садржати мање од 5 карактера. (и још 1 грешака)","errors":{…}}`, and an English one the English texts.
- Length rules count characters, not bytes, so Cyrillic names aren't cut short.

The `lang` module, the language middleware and the helpers that build the rules come in Phase 2.

## As built (2026-12-12)

Phase 2 built the `lang` module, the language middleware and the validation helpers ([013](013-phase-2-sign-in-and-languages.md#as-built-2026-12-12)). Different from the above:

- **Latin's validation messages are laravel-lang's own Latin file,** as the PHP version had them (013, choice 1). Everything else in Latin is derived when the files load.
  - Derived, the app's own 148 Latin strings come out exactly as PHP's.
  - Derived, the summary and the current-password mismatch lose laravel-lang's capitals.
- **English validation and sign-in messages are Laravel 13's own files** (013, choice 2), since the PHP version's `lang/en` didn't have them.
- **Sentences** such as "The provided password does not match your current password." are keyed by their English text, as in Laravel's JSON files. In English they're their own text.
- **The request's language is a hidden value in the request's context,** not a task-local of our own. `lang::current()` falls back to `APP_LOCALE` outside a request.
- **No plural rules:** PHP's selector didn't know `sr_Cyrl`, so the Serbian summary always took its first form.
- **A missing key isn't reported.** Cyrillic covers every key, and English lacks only the field names in `validation.attributes`, where Laravel too fell back to the field's name.
- **A value of the wrong type gets the framework's English message:** text in a number field, for example. The framework words it before our rules run, so inputs declare `Option` fields and add `required` themselves, which keeps the messages the SPA can trigger in the user's language.
- **Still to come:**
  - sorting with the ICU collation (Phase 3);
  - the error pages' texts (Phase 10);
  - the documents' formatting (Phase 9).
