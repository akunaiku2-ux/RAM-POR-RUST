# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: aff0cd6aa2b8d4f8a526dc705dbd05c8f9eaced0
- waktu: 2026-12-25T12:03:22Z
- status: check=0 clippy=101 test=101

## Clippy (-D warnings)
```
error: returning the result of a `let` binding from a block
   --> crates/unimal-rama/src/attachments.rs:128:5
    |
123 | /     let replaced = lowered
124 | |         .replace(['_', '-'], " ")
125 | |         .split_whitespace()
126 | |         .collect::<Vec<_>>()
127 | |         .join(" ");
    | |___________________- unnecessary `let` binding
128 |       replaced
    |       ^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#let_and_return
--
error: using `contains()` instead of `iter().any()` is more efficient
   --> crates/unimal-rama/src/attachments.rs:172:24
    |
172 |       let has_full_pdf = categories
    |  ________________________^
173 | |         .iter()
174 | |         .any(|category| *category == AttachmentCategory::FullText);
    | |__________________________________________________________________^ help: try: `categories.contains(&AttachmentCategory::FullText)`
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#manual_contains
    = note: `-D clippy::manual-contains` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::manual_contains)]`

error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/downloader.rs:126:9
    |
126 | /         if path.extension().and_then(|ext| ext.to_str()) == Some("part") {
127 | |             if std::fs::remove_file(&path).is_ok() {
128 | |                 removed += 1;
129 | |             }
130 | |         }
    | |_________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
    = note: `-D clippy::collapsible-if` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:149:5
    |
149 | /     if let Some(rest) = cleaned.strip_prefix("KODEPRODI") {
150 | |         if let Some((code, name)) = rest.split_once('#') {
151 | |             let code = code.trim();
152 | |             let name = name.trim().replace('_', " ");
...   |
157 | |     }
    | |_____^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:224:13
    |
224 | /             if let Some(url) = extract_url(raw_url) {
225 | |                 if let Some(attachment) = build_attachment(&url, access.clone()) {
226 | |                     if !attachments
227 | |                         .iter()
...   |
233 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:225:17
    |
225 | /                 if let Some(attachment) = build_attachment(&url, access.clone()) {
226 | |                     if !attachments
227 | |                         .iter()
228 | |                         .any(|existing| existing.url == attachment.url)
...   |
232 | |                 }
    | |_________________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: this `if` statement can be collapsed
   --> crates/unimal-portal/src/session.rs:139:9
    |
139 | /         if !self.profile.profile.login.csrf_hidden_input.is_empty() {
140 | |             if let Some(token) =
141 | |                 extract_hidden_value(&page.body, &self.profile.profile.login.csrf_hidden_input)
...   |
145 | |         }
    | |_________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
    = note: `-D clippy::collapsible-if` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:413:13
    |
413 | /             if let Some(builder) = record.as_mut() {
414 | |                 if builder.oai_identifier.is_none() {
415 | |                     builder.oai_identifier = Some(trimmed);
416 | |                 }
417 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:420:13
    |
420 | /             if let Some(builder) = record.as_mut() {
421 | |                 if builder.datestamp.is_none() {
422 | |                     builder.datestamp = Some(trimmed);
423 | |                 }
424 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:427:13
    |
427 | /             if let Some(builder) = record.as_mut() {
428 | |                 if !trimmed.is_empty() {
429 | |                     builder.set_specs.push(trimmed);
430 | |                 }
431 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:434:13
    |
434 | /             if let Some(builder) = record.as_mut() {
435 | |                 if builder
436 | |                     .title
437 | |                     .as_ref()
...   |
442 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:445:13
    |
445 | /             if let Some(builder) = record.as_mut() {
446 | |                 if !trimmed.is_empty() {
447 | |                     builder.creators.push(text);
448 | |                 }
449 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:452:13
    |
452 | /             if let Some(builder) = record.as_mut() {
453 | |                 if !trimmed.is_empty() {
454 | |                     builder.advisors.push(text);
455 | |                 }
456 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:459:13
    |
459 | /             if let Some(builder) = record.as_mut() {
460 | |                 if !trimmed.is_empty() {
461 | |                     builder.abstract_parts.push(text);
462 | |                 }
463 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:466:13
    |
466 | /             if let Some(builder) = record.as_mut() {
467 | |                 if builder.qualification_level.is_none() {
468 | |                     builder.qualification_level = Some(trimmed);
469 | |                 }
470 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `impl` can be derived
  --> crates/unimal-portal/src/transport.rs:24:1
   |
24 | / impl Default for TransportPolicy {
25 | |     fn default() -> Self {
26 | |         Self {
27 | |             allow_insecure_http: false,
...  |
30 | | }
   | |_^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#derivable_impls
   = note: `-D clippy::derivable-impls` implied by `-D warnings`
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:473:13
    |
473 | /             if let Some(builder) = record.as_mut() {
474 | |                 if builder.qualification_name.is_none() {
475 | |                     builder.qualification_name = Some(trimmed);
476 | |                 }
477 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:480:13
    |
480 | /             if let Some(builder) = record.as_mut() {
481 | |                 if builder.department.is_none() {
482 | |                     builder.department = Some(text);
483 | |                 }
484 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:488:13
    |
488 | /             if let Some(builder) = record.as_mut() {
489 | |                 if builder.record_type.is_none() {
490 | |                     builder.record_type = Some(text);
491 | |                 }
492 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:495:13
    |
495 | /             if let Some(builder) = record.as_mut() {
496 | |                 if !trimmed.is_empty() {
497 | |                     builder.subjects.push(text);
498 | |                 }
499 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:502:13
    |
502 | /             if let Some(builder) = record.as_mut() {
503 | |                 if builder.issued.is_none() {
504 | |                     builder.issued = Some(trimmed);
505 | |                 }
506 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:509:13
    |
509 | /             if let Some(builder) = record.as_mut() {
510 | |                 if builder.date.is_none() {
511 | |                     builder.date = Some(trimmed);
512 | |                 }
513 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:516:13
    |
516 | /             if let Some(builder) = record.as_mut() {
517 | |                 if builder.eprint_url.is_none() {
518 | |                     builder.eprint_url = extract_url(&text).filter(|url| url.contains("/eprint/"));
519 | |                 }
520 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:531:13
    |
531 | /             if let Some(builder) = record.as_mut() {
532 | |                 if let Some(entry) = builder.attachments.last_mut() {
533 | |                     if entry.1.is_none() {
534 | |                         entry.1 = Some(trimmed);
...   |
537 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:532:17
    |
532 | /                 if let Some(entry) = builder.attachments.last_mut() {
533 | |                     if entry.1.is_none() {
534 | |                         entry.1 = Some(trimmed);
535 | |                     }
536 | |                 }
    | |_________________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:541:13
    |
541 | /             if let Some(builder) = set.as_mut() {
542 | |                 if builder.name.is_none() {
543 | |                     builder.name = Some(trimmed);
544 | |                 }
545 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:548:13
    |
548 | /             if let Some(builder) = set.as_mut() {
549 | |                 if builder.spec.is_none() {
550 | |                     builder.spec = Some(trimmed);
551 | |                 }
552 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:662:17
    |
662 | /                 if popped.as_deref() == Some("record") {
663 | |                     if let Some(builder) = record.take() {
664 | |                         if page.records.len() >= MAX_RECORDS {
665 | |                             return Err(RamaError::TooLarge {
...   |
684 | |                 }
    | |_________________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:685:17
    |
685 | /                 if popped.as_deref() == Some("set") {
686 | |                     if let Some(builder) = set.take() {
687 | |                         if let Some(spec) = builder.spec {
688 | |                             let decoded = setspec::decode_set_spec(&spec);
...   |
697 | |                 }
    | |_________________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:686:21
    |
686 | /                     if let Some(builder) = set.take() {
687 | |                         if let Some(spec) = builder.spec {
688 | |                             let decoded = setspec::decode_set_spec(&spec);
689 | |                             page.sets.push(RamaSet {
...   |
696 | |                     }
    | |_____________________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: field assignment outside of initializer for an instance created with Default::default()
   --> crates/unimal-rama/src/parser.rs:771:13
    |
771 | /             builder.deleted = attr_value(start, "status")
772 | |                 .is_some_and(|status| status.eq_ignore_ascii_case("deleted"));
    | |______________________________________________________________________________^
    |
note: consider initializing the variable with `parser::RecBuilder { deleted: attr_value(start, "status")
                      .is_some_and(|status| status.eq_ignore_ascii_case("deleted")), ..Default::default() }` and removing relevant reassignments
   --> crates/unimal-rama/src/parser.rs:770:13
    |
770 |             let mut builder = RecBuilder::default();
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:788:13
    |
788 | /             if let Some(code) = attr_value(start, "code") {
789 | |                 if page.error_code.is_none() {
790 | |                     page.error_code = Some(code);
791 | |                 }
792 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/parser.rs:802:9
    |
802 | /         if local == "resumptiontoken" {
803 | |             if let Some(expires) = attr_value(start, "expirationdate") {
804 | |                 page.token_expires_at = Some(expires);
805 | |             }
806 | |         }
    | |_________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/sanitize.rs:235:9
    |
235 | /         if digits.len() == 4 {
236 | |             if let Ok(year) = digits.parse::<i32>() {
237 | |                 if (1960..=current_year + 1).contains(&year) {
238 | |                     return Some(year);
...   |
241 | |         }
    | |_________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
--
error: this `if` statement can be collapsed
   --> crates/unimal-rama/src/sanitize.rs:236:13
    |
236 | /             if let Ok(year) = digits.parse::<i32>() {
237 | |                 if (1960..=current_year + 1).contains(&year) {
238 | |                     return Some(year);
239 | |                 }
240 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
    |
--
error: manual implementation of `.is_multiple_of()`
 --> crates/unimal-rama/src/setspec.rs:7:28
  |
7 |         !seg.is_empty() && seg.len() % 2 == 0 && seg.bytes().all(|b| b.is_ascii_hexdigit());
  |                            ^^^^^^^^^^^^^^^^^^ help: replace with: `seg.len().is_multiple_of(2)`
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#manual_is_multiple_of
  = note: `-D clippy::manual-is-multiple-of` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(clippy::manual_is_multiple_of)]`

error: this `if` statement can be collapsed
  --> crates/unimal-rama/src/setspec.rs:73:9
   |
73 | /         if let Some(rest) = decoded.strip_prefix("subjects=") {
74 | |             if !rest.is_empty() && !out.iter().any(|existing| existing == rest) {
75 | |                 out.push(rest.to_owned());
76 | |             }
77 | |         }
   | |_________^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#collapsible_if
help: collapse nested if block
   |
--
error: could not compile `unimal-portal` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `unimal-rama` (lib) due to 35 previous errors
error: very complex type used. Consider factoring parts into `type` definitions
   --> crates/unimal-portal/src/session.rs:203:16
    |
203 |         posts: Mutex<Vec<(String, Vec<(String, String)>)>>,
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#type_complexity
    = note: `-D clippy::type-complexity` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::type_complexity)]`

error: field assignment outside of initializer for an instance created with Default::default()
   --> crates/unimal-portal/src/session.rs:284:9
    |
284 | /         http.login_body =
285 | |             "<form id=\"login\"><input type=\"hidden\" name=\"csrf_token\" value=\"abc\"></form>"
286 | |                 .to_owned();
    | |____________________________^
    |
note: consider initializing the variable with `session::tests::FakeHttp { login_body: "<form id=\"login\"><input type=\"hidden\" name=\"csrf_token\" value=\"abc\"></form>"
                      .to_owned(), data_body: "<html>Dashboard mahasiswa</html>".to_owned(), ..Default::default() }` and removing relevant reassignments
   --> crates/unimal-portal/src/session.rs:283:9
    |
283 |         let mut http = FakeHttp::default();
--
error: field assignment outside of initializer for an instance created with Default::default()
   --> crates/unimal-portal/src/session.rs:310:9
    |
310 |         http.login_body = "<form id=\"login\"></form>".to_owned();
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
note: consider initializing the variable with `session::tests::FakeHttp { login_body: "<form id=\"login\"></form>".to_owned(), data_body: "<form id=\"login\"></form>".to_owned(), ..Default::default() }` and removing relevant reassignments
   --> crates/unimal-portal/src/session.rs:309:9
    |
309 |         let mut http = FakeHttp::default();
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#field_reassign_with_default

error: could not compile `unimal-portal` (lib test) due to 5 previous errors
error: could not compile `unimal-rama` (lib test) due to 35 previous errors
note: consider initializing the variable with `session::tests::FakeHttp { login_body: "<form id=\"login\"><input type=\"hidden\" name=\"csrf_token\" value=\"abc\"></form>"
                      .to_owned(), data_body: "<html>Dashboard mahasiswa</html>".to_owned(), ..Default::default() }` and removing relevant reassignments
   --> crates/unimal-portal/src/session.rs:283:9
    |
283 |         let mut http = FakeHttp::default();
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#field_reassign_with_default
    = note: `-D clippy::field-reassign-with-default` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::field_reassign_with_default)]`

error: field assignment outside of initializer for an instance created with Default::default()
   --> crates/unimal-portal/src/session.rs:310:9
    |
310 |         http.login_body = "<form id=\"login\"></form>".to_owned();
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
note: consider initializing the variable with `session::tests::FakeHttp { login_body: "<form id=\"login\"></form>".to_owned(), data_body: "<form id=\"login\"></form>".to_owned(), ..Default::default() }` and removing relevant reassignments
   --> crates/unimal-portal/src/session.rs:309:9
    |
309 |         let mut http = FakeHttp::default();
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#field_reassign_with_default

error: could not compile `unimal-portal` (lib test) due to 5 previous errors
error: could not compile `unimal-rama` (lib test) due to 35 previous errors
```

## Test (ringkas)
```
test diff::tests::ac08_first_snapshot_has_no_events ... ok
test diff::tests::ac09_grade_change_produces_one_event ... ok
test diff::tests::removed_course_produces_nothing ... ok
test diff::tests::new_course_produces_event_with_null_old_grade ... ok
test diff::tests::unchanged_grades_produce_nothing ... ok
test diff::tests::new_semester_is_treated_as_baseline_row ... ok
test directory::tests::directory_has_expected_entries ... ok
test gpa::tests::ac02_target_is_reachable ... ok
test gpa::tests::ac01_ips_vector ... ok
test gpa::tests::ac03_target_is_impossible ... ok
test directory::tests::portal_is_documented_as_http_only ... ok
test gpa::tests::ac04_retake_best_grade ... ok
test gpa::tests::ac05_retake_all_attempts ... ok
test gpa::tests::already_safe_target_returns_zero ... ok
test gpa::tests::no_remaining_credits_is_an_error ... ok
test gpa::tests::passing_credits_respect_threshold ... ok
test gpa::tests::plus_minus_scale_differs ... ok
test gpa::tests::retake_last_grade_uses_latest_attempt ... ok
test gpa::tests::rounding_helpers ... ok
test gpa::tests::unknown_grades_are_excluded ... ok
test schedule::tests::ac06_adjacent_classes_do_not_conflict ... ok
test schedule::tests::ac07_friday_night_finds_monday_class ... ok
test schedule::tests::duplicates_are_merged_not_conflicting ... ok
test schedule::tests::empty_schedule_is_safe ... ok
test schedule::tests::ongoing_class_is_reported_separately ... ok
test schedule::tests::overlapping_classes_conflict ... ok
test schedule::tests::reminders_are_sorted_and_respect_lead_time ... ok
test schedule::tests::wib_helpers_are_consistent ... ok

test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/build/unimal-core/083301fe52d97762/out/unimal_core-083301fe52d97762)

running 10 tests
test events::tests::clear_removes_listeners ... ok
test events::tests::events_reach_every_listener ... ok
test events::tests::terminal_events_are_flagged ... ok
test events::tests::panicking_listener_does_not_break_others ... ok
test logger::tests::lg02_all_rules_compiled ... ok
test logger::tests::ring_buffer_is_bounded ... ok
test logger::tests::logging_redacts_before_storing ... ok
test selfcheck::tests::self_check_reports_names ... ok
test logger::tests::lg01_sensitive_values_are_redacted ... ok
test selfcheck::tests::all_checks_pass_without_network ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

     Running unittests src/lib.rs (target/debug/build/unimal-db/fec021f809d6a662/out/unimal_db-fec021f809d6a662)

running 28 tests
test fts::tests::db02_fts_operators_are_neutralised ... ok
test fts::tests::db01_sql_injection_is_neutralised ... ok
test fts::tests::diacritics_and_unicode_survive ... ok
test fts::tests::tokens_are_capped_at_sixteen ... ok
test portal_store::tests::scenarios_crud ... ok
test portal_store::tests::purge_removes_everything_portal_related ... ok
test portal_store::tests::grade_events_are_recorded_and_marked_read ... ok
test portal_store::tests::snapshots_round_trip_and_upsert ... ok
test records::tests::bookmarks_are_listed ... ok
test records::tests::attachments_are_preserved_across_upserts ... ok
test records::tests::db03_upsert_keeps_bookmark ... ok
test records::tests::deleted_record_is_tombstoned_and_removed_from_fts ... ok
test records::tests::older_datestamp_is_ignored ... ok
test settings::tests::ranges_are_validated ... ok
test records::tests::search_finds_record_and_respects_filters ... ok
test store::tests::checksum_normalises_line_endings ... ok
test settings::tests::defaults_are_read_from_database ... ok
test settings::tests::saving_round_trips ... ok
test store::tests::db04_migrations_are_idempotent ... ok
test store::tests::db05_checksum_mismatch_is_detected_without_data_loss ... ok
test store::tests::pragmas_are_applied ... ok
test store::tests::schema_too_new_is_rejected ... ok
test sync_state::tests::counters_accumulate ... ok
test tests::bundled_sqlite_is_new_enough ... ok
test tests::fts_query_builder_is_safe ... ok
test sync_state::tests::defaults_are_present ... ok
test sync_state::tests::switching_prefix_clears_token_and_watermark ... ok
test records::tests::db06_bulk_insert_of_ten_thousand_records ... ok

test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.98s

     Running unittests src/lib.rs (target/debug/build/unimal-ffi/3a09d86d093631e1/out/unimal_ffi-3a09d86d093631e1)

running 6 tests
test tests::ff01_panic_becomes_internal_error ... ok
test tests::invalid_inputs_are_rejected ... ok
test tests::gpa_and_schedule_round_trip_through_ffi ... ok
test tests::events_are_forwarded_to_listener ... ok
test tests::self_check_and_lifecycle_work_through_ffi ... FAILED
test tests::settings_are_exposed_as_json ... ok

failures:

---- tests::self_check_and_lifecycle_work_through_ffi stdout ----

thread 'tests::self_check_and_lifecycle_work_through_ffi' (5390) panicked at crates/unimal-ffi/src/lib.rs:714:9:
assertion failed: matches!(handle.search_rama(String::new(), "{}".to_owned(), 10, 0),
    Err(FfiError::EngineClosed))


failures:
    tests::self_check_and_lifecycle_work_through_ffi

test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

error: test failed, to rerun pass `-p unimal-ffi --lib`
     Running unittests src/lib.rs (target/debug/build/unimal-model/3e894d0a4f157427/out/unimal_model-3e894d0a4f157427)

running 15 tests
test tests::grade_letter_parsing ... ok
test tests::no_rdf_metadata_source_exists ... ok
test tests::schedule_day_variants ... ok
test tests::json_roundtrip_of_record ... ok
test tests::selector_status_never_escalates ... ok
test tests::page_limit_is_clamped ... ok
test tests::status_code_roundtrip ... ok
test tests::unknown_qualification_maps_to_none ... ok
test timefmt::tests::epoch_formats_correctly ... ok
test timefmt::tests::future_check_uses_margin ... ok
test timefmt::tests::invalid_values_return_none ... ok
test timefmt::tests::parsing_round_trips ... ok
test timeparse::tests::clock_variants_are_parsed ... ok
test timeparse::tests::formatting_is_zero_padded ... ok
test timeparse::tests::ranges_require_positive_duration ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/build/unimal-net/8645ad840ffd5fa9/out/unimal_net-8645ad840ffd5fa9)

running 13 tests
test allowlist::tests::allows_exact_host_only ... ok
test allowlist::tests::dl02_evil_domain_rejected ... ok
test allowlist::tests::http_rejected_without_consent ... ok
test allowlist::tests::dl01_localhost_redirect_target_rejected ... ok
test allowlist::tests::private_ranges_are_blocked ... ok
test allowlist::tests::rama_scheme_is_upgraded ... ok
test allowlist::tests::suffix_matching_is_label_aware ... ok
test limits::tests::declared_length_over_limit_is_rejected ... ok
test allowlist::tests::userinfo_and_custom_port_rejected ... ok
test tests::tls_config_can_be_built_without_jni ... ok
test tests::base_client_uses_embedded_roots ... ok
test limits::tests::read_limited_stops_at_limit ... ok
test limits::tests::read_limited_accepts_under_limit ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/build/unimal-portal/804ec787b455ac01/out/unimal_portal-804ec787b455ac01)

running 30 tests
test http::tests::client_requires_no_network_to_build ... ok
test parser::tests::pt03_default_profile_cannot_parse ... ok
test parser::tests::login_page_detection_uses_profile ... ok
test parser::tests::bad_rows_are_warnings_without_data ... ok
test parser::tests::pt07_missing_table_is_layout_changed ... ok
test parser::tests::pt06_custom_profile_parses_synthetic_fixture ... ok
test selectors::tests::invalid_selectors_are_rejected ... ok
test selectors::tests::oversized_profiles_are_rejected ... ok
test selectors::tests::destructive_selectors_are_not_special_cased ... ok
test parser::tests::sks_outside_range_is_rejected ... ok
test selectors::tests::pt03_default_profile_is_unverified_and_empty ... ok
test selectors::tests::pt04_foreign_submit_url_is_rejected ... ok
test selectors::tests::pt05_import_never_escalates_to_verified ... ok
test session::tests::hidden_values_are_extracted ... ok
test selectors::tests::unknown_fields_are_rejected ... ok
test session::tests::data_pages_require_login ... ok
test session::tests::pt01_insecure_http_without_consent_sends_no_post ... ok
test session::tests::pt03_unverified_profile_sends_nothing ... ok
test session::tests::invalid_credentials_trigger_cooldown_after_three_attempts ... ok
test session::tests::successful_login_sets_session_and_drops_credentials ... ok
test transport::tests::http_only_without_tls_failure ... ok
test transport::tests::https_always_wins_even_with_consent ... ok
test transport::tests::https_is_preferred ... ok
test transport::tests::pt01_insecure_http_requires_consent ... ok
test transport::tests::pt02_other_hosts_are_rejected ... ok
test parser::tests::oversized_html_is_rejected ... ok
test transport::tests::tls_failure_is_reported_explicitly ... ok
test transport::tests::unreachable_is_reported ... ok
test snapshot::tests::schedule_round_trip ... ok
test snapshot::tests::khs_round_trip_and_purge ... ok

test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src/lib.rs (target/debug/build/unimal-rama/73d28dc1da524501/out/unimal_rama-73d28dc1da524501)

running 74 tests
test advisors::tests::advisor_key_is_order_insensitive_and_drops_titles ... ok
test advisors::tests::stopwords_are_ignored ... ok
test advisors::tests::unpublished_records_can_be_excluded ... ok
test attachments::tests::dl07_hostile_file_names_are_neutralised ... ok
test attachments::tests::extensions_are_normalised ... ok
test advisors::tests::summaries_group_and_count ... ok
test attachments::tests::file_names_are_percent_decoded_once ... ok
test attachments::tests::hostile_names_never_panic ... ok
test attachments::tests::slots_are_parsed_from_both_patterns ... ok
test attachments::tests::long_names_are_truncated_with_extension ... ok
test attachments::tests::tiers_follow_categories ... ok
test attachments::tests::pa03_pa05_pa16_categories ... ok
test client::tests::backoff_grows_and_is_bounded ... ok
test client::tests::from_parameter_is_included_when_present ... ok
test client::tests::polite_delay_is_never_below_one_second ... ok
test client::tests::token_is_percent_encoded_exactly ... ok
test client::tests::hv11_requests_never_use_rdf ... ok
test downloader::tests::dl03_dl04_magic_bytes_are_verified ... ok
test downloader::tests::dl01_dl02_urls_are_validated ... ok
test downloader::tests::dl06_lru_prefers_oldest_and_spares_bookmarks ... ok
test downloader::tests::files_under_quota_are_untouched ... ok
test downloader::tests::dl07_cache_paths_are_sanitised ... ok
test downloader::tests::plans_reject_unknown_types_and_bad_hosts ... ok
test export::tests::csv_quotes_commas_and_quotes ... ok
test export::tests::deleted_records_are_not_exported ... ok
test export::tests::ex01_csv_formula_is_neutralised ... ok
test export::tests::ex02_bibtex_special_characters_are_escaped ... ok
test export::tests::ex03_ris_records_end_with_er ... ok
test downloader::tests::part_files_are_cleaned ... ok
test export::tests::undergraduate_uses_misc_with_howpublished ... ok
test export::tests::export_caps_record_count ... ok
test integration_tests::harvested_records_are_searchable ... ok
test integration_tests::hv01_two_pages_are_harvested_with_polite_delay ... ok
test integration_tests::hv02_token_with_encoded_equals_is_forwarded_verbatim ... ok
test integration_tests::hv04_no_records_match_completes_and_advances_watermark ... ok
test integration_tests::hv03_bad_token_falls_back_and_retries_once ... ok
test integration_tests::hv06_cancellation_stops_immediately ... ok
test integration_tests::hv05_rate_limit_waits_long_enough ... ok
test integration_tests::hv10_second_start_is_rejected ... ok
test integration_tests::hv07_resume_after_restart_continues_from_token ... ok
test parser::tests::entity_references_are_decoded ... ok
test parser::tests::error_pages_report_codes ... ok
test integration_tests::hv08_quick_recent_never_advances_watermark_without_history ... ok
test parser::tests::hostile_details_never_panic ... ok
test parser::tests::language_field_is_ignored ... ok
test parser::tests::pa02_deleted_header_produces_tombstone ... ok
test parser::tests::pa01_s2_basic_record ... ok
test parser::tests::pa04_no_attachments_is_metadata_only ... ok
test parser::tests::pa03_pa05_attachment_categories_and_slots ... ok
test parser::tests::pa07_unpublished_status_is_stored ... ok
test parser::tests::pa11_oai_dc_fallback_separates_url_from_citation ... ok
test parser::tests::pa12_doctype_with_entities_is_rejected ... ok
test parser::tests::pa13_truncated_xml_is_an_error ... ok
test integration_tests::hv09_repeated_token_is_a_loop ... ok
test parser::tests::pa14_html_page_is_unexpected_content ... ok
test parser::tests::pa15_department_without_code_gets_stable_hash ... ok
test parser::tests::record_without_identifier_is_skipped_not_fatal ... ok
test parser::tests::sets_page_is_parsed_with_hex_decoding ... ok
test parser::tests::unknown_entity_is_rejected ... ok
test integration_tests::hv11_harvest_requests_never_contain_rdf ... ok
test sanitize::tests::cleaning_is_idempotent ... ok
test sanitize::tests::control_characters_are_removed ... ok
test sanitize::tests::emails_are_redacted ... ok
test sanitize::tests::pa08_partial_dates_are_parsed ... ok
test sanitize::tests::ocr_spacing_is_detected ... ok
test sanitize::tests::pa09_degree_sign_is_normalised ... ok
test sanitize::tests::pa10_nim_is_stripped_from_display_name ... ok
test sanitize::tests::short_hash_is_stable_and_prefixed ... ok
test setspec::tests::driver_literal_is_preserved ... ok
test setspec::tests::hostile_input_never_panics ... ok
test setspec::tests::kinds_are_classified ... ok
test setspec::tests::status_and_subjects_are_extracted ... ok
test setspec::tests::ss_01_to_ss_07 ... ok
test setspec::tests::ss_primary_decoding ... ok

test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

   Doc-tests unimal_academic

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
--
error: 1 target failed:
    `-p unimal-ffi --lib`
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.98s
test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Sisa error check
```
```

## Tail test
```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_db

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_ffi

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_model

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_net

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_portal

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests unimal_rama

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 1 target failed:
    `-p unimal-ffi --lib`
```
