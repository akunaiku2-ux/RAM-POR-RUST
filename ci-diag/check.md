# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: 5603b6f7b4fe98c54983486456ede3e2661db051
- waktu: 2026-12-25T11:50:35Z

```
20:error[E0433]: cannot find module or crate `reqwest` in this scope
21-   --> crates/unimal-rama/src/client.rs:158:34
22-    |
23-158 | fn retry_after_seconds(headers: &reqwest::header::HeaderMap) -> Option<u32> {
24-    |                                  ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
25-    |
26-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
27-
28:error[E0433]: cannot find module or crate `reqwest` in this scope
29-   --> crates/unimal-rama/src/client.rs:159:29
30-    |
31-159 |     let value = headers.get(reqwest::header::RETRY_AFTER)?;
32-    |                             ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
33-    |
34-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
35-
36:error[E0433]: cannot find module or crate `reqwest` in this scope
37-   --> crates/unimal-rama/src/client.rs:186:26
38-    |
39-186 |             if status == reqwest::StatusCode::TOO_MANY_REQUESTS
40-    |                          ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
41-    |
42-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
43-
44:error[E0433]: cannot find module or crate `reqwest` in this scope
45-   --> crates/unimal-rama/src/client.rs:187:30
46-    |
47-187 |                 || status == reqwest::StatusCode::SERVICE_UNAVAILABLE
48-    |                              ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
49-    |
50-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
51-
52:error[E0433]: cannot find module or crate `reqwest` in this scope
53-   --> crates/unimal-portal/src/transport.rs:150:19
54-    |
55-150 |         .redirect(reqwest::redirect::Policy::custom(move |attempt| {
56-    |                   ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
57-    |
58-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
59-
60:error[E0425]: cannot find type `AttachmentCategory` in this scope
61-   --> crates/unimal-rama/src/parser.rs:235:29
62-    |
63-235 |         let categories: Vec<AttachmentCategory> = attachments
64-    |                             ^^^^^^^^^^^^^^^^^^ not found in this scope
65-    |
66-help: you might be missing a type parameter
67-    |
68-205 | impl<AttachmentCategory> RecBuilder {
69-    |     ++++++++++++++++++++
70-
71:error[E0631]: type mismatch in function arguments
72-   --> crates/unimal-rama/src/harvester.rs:186:38
73-    |
74-186 |         let mut state = db.with_conn(sync_state::load)?;
75-    |                            --------- ^^^^^^^^^^^^^^^^
76-    |                            |         |
77-    |                            |         expected due to this
78-    |                            |         found signature defined here
79-    |                            required by a bound introduced by this call
80-    |
81-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
97:error[E0631]: type mismatch in function arguments
98-   --> crates/unimal-rama/src/harvester.rs:197:42
99-    |
100-197 |                 let state = db.with_conn(sync_state::load)?;
101-    |                                --------- ^^^^^^^^^^^^^^^^
102-    |                                |         |
103-    |                                |         expected due to this
104-    |                                |         found signature defined here
105-    |                                required by a bound introduced by this call
106-    |
107-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
123:error[E0631]: type mismatch in function arguments
124-   --> crates/unimal-portal/src/snapshot.rs:106:21
125-    |
126-106 |     Ok(db.with_conn(portal_store::list_snapshots)?)
127-    |           --------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
128-    |           |         |
129-    |           |         expected due to this
130-    |           |         found signature defined here
131-    |           required by a bound introduced by this call
132-    |
133-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
149:error[E0631]: type mismatch in function arguments
150-   --> crates/unimal-portal/src/snapshot.rs:111:21
151-    |
152-111 |     Ok(db.with_conn(portal_store::purge)?)
153-    |           --------- ^^^^^^^^^^^^^^^^^^^
154-    |           |         |
155-    |           |         expected due to this
156-    |           |         found signature defined here
157-    |           required by a bound introduced by this call
158-    |
159-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
175:error[E0631]: type mismatch in function arguments
176-   --> crates/unimal-portal/src/snapshot.rs:106:21
177-    |
178-106 |     Ok(db.with_conn(portal_store::list_snapshots)?)
179-    |           --------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
180-    |           |         |
181-    |           |         expected due to this
182-    |           |         found signature defined here
183-    |           required by a bound introduced by this call
184-    |
185-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
201:error[E0382]: borrow of moved value: `stem`
202-  --> crates/unimal-rama/src/attachments.rs:86:19
203-   |
204-67 |     let stem = if WINDOWS_RESERVED.contains(&lower_stem.as_str()) {
205-   |         ---- move occurs because `stem` has type `String`, which does not implement the `Copy` trait
206-...
207-74 |         stem
208-   |         ---- value moved here
209-...
210-86 |         for ch in stem.chars() {
211-   |                   ^^^^ value borrowed here after move
--
219:error[E0631]: type mismatch in function arguments
220-   --> crates/unimal-portal/src/snapshot.rs:111:21
221-    |
222-111 |     Ok(db.with_conn(portal_store::purge)?)
223-    |           --------- ^^^^^^^^^^^^^^^^^^^
224-    |           |         |
225-    |           |         expected due to this
226-    |           |         found signature defined here
227-    |           required by a bound introduced by this call
228-    |
229-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
245:error[E0433]: cannot find module or crate `reqwest` in this scope
246-  --> crates/unimal-portal/src/http.rs:12:17
247-   |
248-12 |     client: Arc<reqwest::Client>,
249-   |                 ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
250-   |
251-   = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
252-
253:error[E0433]: cannot find module or crate `reqwest` in this scope
254-   --> crates/unimal-portal/src/transport.rs:107:13
255-    |
256-107 |     client: reqwest::Client,
257-    |             ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
258-    |
259-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
260-
261:error[E0433]: cannot find module or crate `reqwest` in this scope
262-   --> crates/unimal-portal/src/transport.rs:145:60
263-    |
264-145 | pub fn session_client(allow_insecure_http: bool) -> Result<reqwest::Client, PortalError> {
265-    |                                                            ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
266-    |
267-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
268-
269:error[E0433]: cannot find module or crate `reqwest` in this scope
270-   --> crates/unimal-portal/src/transport.rs:170:29
271-    |
272-170 | pub type SharedClient = Arc<reqwest::Client>;
273-    |                             ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
274-    |
275-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
276-
277-Some errors have detailed explanations: E0433, E0631.
278-For more information about an error, try `rustc --explain E0433`.
279:error: could not compile `unimal-portal` (lib) due to 7 previous errors
280-warning: build failed, waiting for other jobs to finish...
281:error[E0433]: cannot find module or crate `reqwest` in this scope
282-   --> crates/unimal-rama/src/client.rs:147:13
283-    |
284-147 |     client: reqwest::Client,
285-    |             ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
286-    |
287-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
288-
289:error[E0433]: cannot find module or crate `reqwest` in this scope
290-   --> crates/unimal-rama/src/downloader.rs:168:14
291-    |
292-168 |     client: &reqwest::Client,
293-    |              ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
294-    |
295-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
296-
297:error[E0433]: cannot find module or crate `reqwest` in this scope
298-   --> crates/unimal-rama/src/downloader.rs:207:28
299-    |
300-207 | fn map_reqwest_error(err: &reqwest::Error) -> RamaError {
301-    |                            ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
302-    |
303-    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`
304-
305-Some errors have detailed explanations: E0382, E0425, E0433, E0631.
306-For more information about an error, try `rustc --explain E0382`.
307:error: could not compile `unimal-rama` (lib) due to 11 previous errors
308:error: could not compile `unimal-portal` (lib test) due to 7 previous errors
309:error: could not compile `unimal-rama` (lib test) due to 11 previous errors
310-warning: unused dependency `thiserror`
311-  --> crates/unimal-model/Cargo.toml:11:1
312-   |
313-11 | thiserror = "2.0.24"
314-   | ^^^^^^^^^^^^^^^^^^^^
315-   |
316-   = note: `cargo::unused_dependencies` is set to `warn` by default
317-help: consider removing the dependency on `thiserror`
318-warning: `unimal-model` (manifest) generated 1 warning
319-warning: unused dependency `regex`
```

## Tail (80 baris terakhir)
```
12 |     client: Arc<reqwest::Client>,
   |                 ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
   |
   = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`

error[E0433]: cannot find module or crate `reqwest` in this scope
   --> crates/unimal-portal/src/transport.rs:107:13
    |
107 |     client: reqwest::Client,
    |             ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
    |
    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`

error[E0433]: cannot find module or crate `reqwest` in this scope
   --> crates/unimal-portal/src/transport.rs:145:60
    |
145 | pub fn session_client(allow_insecure_http: bool) -> Result<reqwest::Client, PortalError> {
    |                                                            ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
    |
    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`

error[E0433]: cannot find module or crate `reqwest` in this scope
   --> crates/unimal-portal/src/transport.rs:170:29
    |
170 | pub type SharedClient = Arc<reqwest::Client>;
    |                             ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
    |
    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`

Some errors have detailed explanations: E0433, E0631.
For more information about an error, try `rustc --explain E0433`.
error: could not compile `unimal-portal` (lib) due to 7 previous errors
warning: build failed, waiting for other jobs to finish...
error[E0433]: cannot find module or crate `reqwest` in this scope
   --> crates/unimal-rama/src/client.rs:147:13
    |
147 |     client: reqwest::Client,
    |             ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
    |
    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`

error[E0433]: cannot find module or crate `reqwest` in this scope
   --> crates/unimal-rama/src/downloader.rs:168:14
    |
168 |     client: &reqwest::Client,
    |              ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
    |
    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`

error[E0433]: cannot find module or crate `reqwest` in this scope
   --> crates/unimal-rama/src/downloader.rs:207:28
    |
207 | fn map_reqwest_error(err: &reqwest::Error) -> RamaError {
    |                            ^^^^^^^ use of unresolved module or unlinked crate `reqwest`
    |
    = help: if you wanted to use a crate named `reqwest`, use `cargo add reqwest` to add it to your `Cargo.toml`

Some errors have detailed explanations: E0382, E0425, E0433, E0631.
For more information about an error, try `rustc --explain E0382`.
error: could not compile `unimal-rama` (lib) due to 11 previous errors
error: could not compile `unimal-portal` (lib test) due to 7 previous errors
error: could not compile `unimal-rama` (lib test) due to 11 previous errors
warning: unused dependency `thiserror`
  --> crates/unimal-model/Cargo.toml:11:1
   |
11 | thiserror = "2.0.24"
   | ^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `thiserror`
warning: `unimal-model` (manifest) generated 1 warning
warning: unused dependency `regex`
  --> crates/unimal-rama/Cargo.toml:19:1
   |
19 | regex = "1.11"
   | ^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `regex`
warning: `unimal-rama` (manifest) generated 1 warning
```
