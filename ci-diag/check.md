# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: 6f926b85e4f3dabaca11cf0093bb5e679aabcef0
- waktu: 2026-12-25T11:52:19Z

```
21:error[E0432]: unresolved import `unimal_db::store::MIN_SQLITE_VERSION`
22- --> crates/unimal-core/src/selfcheck.rs:3:34
23-  |
24-3 | use unimal_db::store::{Database, MIN_SQLITE_VERSION};
25-  |                                  ^^^^^^^^^^^^^^^^^^ no `MIN_SQLITE_VERSION` in `store`
26-
27:error[E0515]: cannot return value referencing temporary value
28-    --> crates/unimal-core/src/engine.rs:1071:5
29-     |
30-1071 | /     rusqlite::params![
31-1072 | |         set.set_spec_raw,
32-1073 | |         set.set_spec_decoded,
33-1074 | |         set.set_kind,
34-1075 | |         set.set_name,
35-1076 | |         now_ms
36-1077 | |     ]
37-     | |     ^
--
44:error[E0515]: cannot return value referencing function parameter `now_ms`
45-    --> crates/unimal-core/src/engine.rs:1071:5
46-     |
47-1071 | /     rusqlite::params![
48-1072 | |         set.set_spec_raw,
49-1073 | |         set.set_spec_decoded,
50-1074 | |         set.set_kind,
51-1075 | |         set.set_name,
52-1076 | |         now_ms
53-1077 | |     ]
54-     | |     ^
--
61:error[E0631]: type mismatch in function arguments
62-   --> crates/unimal-core/src/engine.rs:107:44
63-    |
64-107 |         let loaded_settings = db.with_conn(db_settings::load)?;
65-    |                                  --------- ^^^^^^^^^^^^^^^^^
66-    |                                  |         |
67-    |                                  |         expected due to this
68-    |                                  |         found signature defined here
69-    |                                  required by a bound introduced by this call
70-    |
71-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
87:error[E0631]: type mismatch in function arguments
88-   --> crates/unimal-core/src/engine.rs:107:44
89-    |
90-107 |         let loaded_settings = db.with_conn(db_settings::load)?;
91-    |                                  --------- ^^^^^^^^^^^^^^^^^
92-    |                                  |         |
93-    |                                  |         expected due to this
94-    |                                  |         found signature defined here
95-    |                                  required by a bound introduced by this call
96-    |
97-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
113:error[E0631]: type mismatch in function arguments
114-   --> crates/unimal-core/src/engine.rs:249:30
115-    |
116-249 |         Ok(self.db.with_conn(records::list_departments)?)
117-    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^^^^
118-    |                    |         |
119-    |                    |         expected due to this
120-    |                    |         found signature defined here
121-    |                    required by a bound introduced by this call
122-    |
123-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
139:error[E0631]: type mismatch in function arguments
140-   --> crates/unimal-core/src/engine.rs:255:30
141-    |
142-255 |         Ok(self.db.with_conn(records::list_subjects)?)
143-    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^
144-    |                    |         |
145-    |                    |         expected due to this
146-    |                    |         found signature defined here
147-    |                    required by a bound introduced by this call
148-    |
149-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
165:error[E0631]: type mismatch in function arguments
166-   --> crates/unimal-core/src/engine.rs:249:30
167-    |
168-249 |         Ok(self.db.with_conn(records::list_departments)?)
169-    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^^^^
170-    |                    |         |
171-    |                    |         expected due to this
172-    |                    |         found signature defined here
173-    |                    required by a bound introduced by this call
174-    |
175-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
191:error[E0631]: type mismatch in function arguments
192-   --> crates/unimal-core/src/engine.rs:279:39
193-    |
194-279 |         let state = self.db.with_conn(sync_state::load)?;
195-    |                             --------- ^^^^^^^^^^^^^^^^
196-    |                             |         |
197-    |                             |         expected due to this
198-    |                             |         found signature defined here
199-    |                             required by a bound introduced by this call
200-    |
201-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
217:error[E0631]: type mismatch in function arguments
218-   --> crates/unimal-core/src/engine.rs:255:30
219-    |
220-255 |         Ok(self.db.with_conn(records::list_subjects)?)
221-    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^
222-    |                    |         |
223-    |                    |         expected due to this
224-    |                    |         found signature defined here
225-    |                    required by a bound introduced by this call
226-    |
227-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
243:error[E0631]: type mismatch in function arguments
244-   --> crates/unimal-core/src/engine.rs:279:39
245-    |
246-279 |         let state = self.db.with_conn(sync_state::load)?;
247-    |                             --------- ^^^^^^^^^^^^^^^^
248-    |                             |         |
249-    |                             |         expected due to this
250-    |                             |         found signature defined here
251-    |                             required by a bound introduced by this call
252-    |
253-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
269:error[E0631]: type mismatch in function arguments
270-   --> crates/unimal-core/src/engine.rs:504:42
271-    |
272-504 |         let reloaded = self.db.with_conn(db_settings::load)?;
273-    |                                --------- ^^^^^^^^^^^^^^^^^
274-    |                                |         |
275-    |                                |         expected due to this
276-    |                                |         found signature defined here
277-    |                                required by a bound introduced by this call
278-    |
279-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
325:error[E0631]: type mismatch in function arguments
326-   --> crates/unimal-core/src/engine.rs:504:42
327-    |
328-504 |         let reloaded = self.db.with_conn(db_settings::load)?;
329-    |                                --------- ^^^^^^^^^^^^^^^^^
330-    |                                |         |
331-    |                                |         expected due to this
332-    |                                |         found signature defined here
333-    |                                required by a bound introduced by this call
334-    |
335-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
351:error[E0631]: type mismatch in function arguments
352-   --> crates/unimal-core/src/engine.rs:618:30
353-    |
354-618 |         Ok(self.db.with_conn(portal_store::mark_grade_events_read)?)
355-    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
356-    |                    |         |
357-    |                    |         expected due to this
358-    |                    |         found signature defined here
359-    |                    required by a bound introduced by this call
360-    |
361-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
377:error[E0631]: type mismatch in function arguments
378-   --> crates/unimal-core/src/engine.rs:618:30
379-    |
380-618 |         Ok(self.db.with_conn(portal_store::mark_grade_events_read)?)
381-    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
382-    |                    |         |
383-    |                    |         expected due to this
384-    |                    |         found signature defined here
385-    |                    required by a bound introduced by this call
386-    |
387-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
403:error[E0631]: type mismatch in function arguments
404-   --> crates/unimal-core/src/engine.rs:740:30
405-    |
406-740 |         Ok(self.db.with_conn(portal_store::list_scenarios)?)
407-    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
408-    |                    |         |
409-    |                    |         expected due to this
410-    |                    |         found signature defined here
411-    |                    required by a bound introduced by this call
412-    |
413-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
429:error[E0631]: type mismatch in function arguments
430-   --> crates/unimal-core/src/engine.rs:740:30
431-    |
432-740 |         Ok(self.db.with_conn(portal_store::list_scenarios)?)
433-    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
434-    |                    |         |
435-    |                    |         expected due to this
436-    |                    |         found signature defined here
437-    |                    required by a bound introduced by this call
438-    |
439-    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
--
455:error[E0382]: use of moved value: `cancel`
456-   --> crates/unimal-core/src/engine.rs:405:14
457-    |
458-388 |         let cancel = self.fresh_cancel();
459-    |             ------ move occurs because `cancel` has type `CancellationToken`, which does not implement the `Copy` trait
460-389 |         self.bus.emit(CoreEvent::SyncStarted { mode });
461-390 |         handle.spawn(async move {
462-    |                      ---------- value moved here
463-...
464-397 |             let result = engine.sync_once(mode, cancel).await;
465-    |                                                 ------ variable moved due to use in coroutine
--
491:error: could not compile `unimal-core` (lib) due to 11 previous errors; 4 warnings emitted
492-warning: build failed, waiting for other jobs to finish...
493-warning: `unimal-core` (lib test) generated 3 warnings (3 duplicates)
494:error: could not compile `unimal-core` (lib test) due to 11 previous errors; 4 warnings emitted
```

## Tail (80 baris terakhir)
```
note: required by a bound in `Database::with_conn`
   --> crates/unimal-db/src/store.rs:117:17
    |
 76 | impl Database {
...
115 |     pub fn with_conn<T>(
116 |         &self,
117 |         f: impl FnOnce(&mut Connection) -> Result<T, DbError>,
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `Database::with_conn`
help: consider wrapping the function in a closure
    |
740 |         Ok(self.db.with_conn(|conn: &mut Connection| portal_store::list_scenarios(&*conn))?)
    |                              +++++++++++++++++++++++                             ++++++++

error[E0631]: type mismatch in function arguments
   --> crates/unimal-core/src/engine.rs:740:30
    |
740 |         Ok(self.db.with_conn(portal_store::list_scenarios)?)
    |                    --------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                    |         |
    |                    |         expected due to this
    |                    |         found signature defined here
    |                    required by a bound introduced by this call
    |
    = note: expected function signature `for<'a> fn(&'a mut Connection) -> _`
               found function signature `fn(&Connection) -> _`
note: required by a bound in `unimal_db::Database::with_conn`
   --> crates/unimal-db/src/store.rs:117:17
    |
 76 | impl Database {
...
115 |     pub fn with_conn<T>(
116 |         &self,
117 |         f: impl FnOnce(&mut Connection) -> Result<T, DbError>,
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `Database::with_conn`
help: consider wrapping the function in a closure
    |
740 |         Ok(self.db.with_conn(|conn: &mut Connection| portal_store::list_scenarios(&*conn))?)
    |                              +++++++++++++++++++++++                             ++++++++

error[E0382]: use of moved value: `cancel`
   --> crates/unimal-core/src/engine.rs:405:14
    |
388 |         let cancel = self.fresh_cancel();
    |             ------ move occurs because `cancel` has type `CancellationToken`, which does not implement the `Copy` trait
389 |         self.bus.emit(CoreEvent::SyncStarted { mode });
390 |         handle.spawn(async move {
    |                      ---------- value moved here
...
397 |             let result = engine.sync_once(mode, cancel).await;
    |                                                 ------ variable moved due to use in coroutine
...
405 |         drop(cancel);
    |              ^^^^^^ value used here after move
    |
note: consider changing this parameter type in method `sync_once` to borrow instead if owning the value isn't necessary
   --> crates/unimal-core/src/engine.rs:412:17
    |
409 |     async fn sync_once(
    |              --------- in this method
...
412 |         cancel: CancellationToken,
    |                 ^^^^^^^^^^^^^^^^^ this parameter takes ownership of the value
help: consider cloning the value before moving it into the closure
    |
390 ~         let value = cancel.clone();
391 ~         handle.spawn(async move {
392 |             if !engine.guard.try_acquire() {
...
397 |             }
398 ~             let result = engine.sync_once(mode, value).await;
    |

Some errors have detailed explanations: E0382, E0432, E0515, E0631.
For more information about an error, try `rustc --explain E0382`.
warning: `unimal-core` (lib) generated 3 warnings
error: could not compile `unimal-core` (lib) due to 11 previous errors; 4 warnings emitted
warning: build failed, waiting for other jobs to finish...
warning: `unimal-core` (lib test) generated 3 warnings (3 duplicates)
error: could not compile `unimal-core` (lib test) due to 11 previous errors; 4 warnings emitted
```
