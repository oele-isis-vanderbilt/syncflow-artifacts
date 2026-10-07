# Graph Report - syncflow-artifacts  (2026-10-06)

## Corpus Check
<<<<<<< Updated upstream
- 100 files · ~37,773 words
=======
- 101 files · ~38,396 words
>>>>>>> Stashed changes
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: (none) 6, .example 1, .conf 1)

## Summary
<<<<<<< Updated upstream
- 872 nodes · 1524 edges · 51 communities (34 shown, 17 thin omitted)
- Extraction: 99% EXTRACTED · 1% INFERRED · 0% AMBIGUOUS · INFERRED: 9 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2108e310`
=======
- 878 nodes · 1539 edges · 50 communities (33 shown, 17 thin omitted)
- Extraction: 99% EXTRACTED · 1% INFERRED · 0% AMBIGUOUS · INFERRED: 10 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `de82d32d`
>>>>>>> Stashed changes
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- common/models.rs
- devDependencies
- .run_once
- dispatcher_launcher.rs
- InProcessSessionQueue
- [sessionId]/+page.svelte
- common/config.rs
- process_launcher.rs
- ClientError
- AppError
- check-design.mjs
- types.ts
- flowbite-svelte
- SyncFlowError
- SessionCrud
- TrackedLauncher<L>
- SessionsTable.svelte
<<<<<<< Updated upstream
- src/error.rs
=======
- super
>>>>>>> Stashed changes
- artifacts_crud.rs
- launcher/mod.rs
- ArtifactList.svelte
- RoomRegistry
- Docker
<<<<<<< Updated upstream
- FormField.svelte
- tests/config.rs
- main.rs
=======
- tests/config.rs
- FormField.svelte
>>>>>>> Stashed changes
- session_listener.rs
- SyncFlow Artifacts
- Syncflow Artifacts
- compilerOptions
- Design system
- TranscriptRenderer.svelte
- SyncFlow Artifacts Web UI
- backend.md
- MockLauncher
- RoomLauncher
- NewSessionMessage
- +layout.ts
- rules/design-system.md
- ui-component.md
- app.d.ts
- #lib/assets/favicon.svg
- package.json
- prettier.config.js
- ./layout.css
- syncflow-artifacts
- .claude/CLAUDE.md

## God Nodes (most connected - your core abstractions)
1. `ClientError` - 52 edges
2. `AppError` - 45 edges
3. `SyncFlowError` - 21 edges
4. `NewSessionMessage` - 21 edges
5. `SessionCrud` - 19 edges
6. `flowbite-svelte` - 16 edges
7. `TranscriptArtifact` - 15 edges
8. `InProcessSessionQueue` - 15 edges
9. `StreamLauncher` - 15 edges
10. `RedisClient` - 15 edges

## Surprising Connections (you probably didn't know these)
- `Commands (run from `web/`)` --references--> `check()`  [INFERRED]
  .claude/rules/frontend.md → web/scripts/check-design.mjs
- `parse()` --references--> `AppConfig`  [EXTRACTED]
  tests/config.rs → src/common/config.rs
- `get_session_details_syncflow()` --calls--> `get_session_details()`  [INFERRED]
  src/api/sessions.rs → src/syncflow/client.rs
- `run()` --references--> `RedisConfig`  [EXTRACTED]
  src/room/room_task.rs → src/common/config.rs
- `query_artifacts()` --references--> `AppError`  [EXTRACTED]
  src/api/artifacts.rs → src/error.rs

## Import Cycles
- 1-file cycle: `src/syncflow/session_listener.rs -> src/syncflow/session_listener.rs`
- 2-file cycle: `src/launcher/mod.rs -> src/syncflow/session_listener.rs -> src/launcher/mod.rs`
- 2-file cycle: `src/redis/client.rs -> src/redis/keys.rs -> src/redis/client.rs`

<<<<<<< Updated upstream
## Communities (51 total, 17 thin omitted)
=======
## Communities (50 total, 17 thin omitted)
>>>>>>> Stashed changes

### Community 0 - "common/models.rs"
Cohesion: 0.05
Nodes (18): Artifact, Transcript, ArtifactKind, Transcript, BaseArtifact, HasArtifactMeta, SessionRecord, SessionStatus (+10 more)

### Community 1 - "devDependencies"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 2 - ".run_once"
Cohesion: 0.20
Nodes (8): ConsumerExit, CancelledByUser, StreamEnded, SyncFlowSessionListener<L>, SyncFlowSessionListenerError, AMQP, Io, QueueNotDeclared

### Community 3 - "dispatcher_launcher.rs"
Cohesion: 0.07
Nodes (13): DispatcherLauncher, DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, MockRoomRunner, test_dispatcher_processes_sessions(), test_launch_enqueues_session(), LivekitRoomRunner, LivekitRoomRunner<H> (+5 more)

### Community 4 - "InProcessSessionQueue"
Cohesion: 0.14
Nodes (8): Claim, ClaimToken, InProcess, InProcessSessionQueue, QueueError, Backend, Closed, SessionQueue

### Community 5 - "[sessionId]/+page.svelte"
Cohesion: 0.12
Nodes (19): ArtifactRequest, ApiError, apiGet(), getSessionDetails(), listSessions(), queryArtifacts(), load(), artifacts (+11 more)

### Community 6 - "common/config.rs"
<<<<<<< Updated upstream
Cohesion: 0.09
Nodes (21): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level() (+13 more)
=======
Cohesion: 0.10
Nodes (17): default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level(), default_stream_key() (+9 more)
>>>>>>> Stashed changes

### Community 7 - "process_launcher.rs"
Cohesion: 0.13
Nodes (7): ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm()

### Community 8 - "ClientError"
Cohesion: 0.06
Nodes (31): RedisConfig, build_redis_url(), ClientError, CrossSlot, InvalidKeyComponent, Redis, create_connection(), DEFAULT_TTL (+23 more)

### Community 9 - "AppError"
Cohesion: 0.05
Nodes (17): init(), AppError, Artifacts, Config, Io, Launch, Logging, Queue (+9 more)

### Community 10 - "check-design.mjs"
Cohesion: 0.09
Nodes (16): Commands (run from `web/`), Data, Frontend (web/), General, Project conventions, Svelte 5, args, check() (+8 more)

### Community 11 - "types.ts"
Cohesion: 0.24
Nodes (8): ArtifactKind, BaseArtifact, SessionDetails, SessionParticipant, SessionRecord, SessionStatus, TranscriptArtifact, WordInfo

### Community 12 - "flowbite-svelte"
Cohesion: 0.09
Nodes (16): flowbite-svelte, { id, label, value = $bindable(null), helper }, inputValue, Props, color, colorMap, Props, { status } (+8 more)

### Community 13 - "SyncFlowError"
<<<<<<< Updated upstream
Cohesion: 0.07
Nodes (24): SyncFlowConfig, NewSyncFlowSession, MockTokenProvider, MockTokenProvider, jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay() (+16 more)
=======
Cohesion: 0.06
Nodes (27): AppConfig, OrchestratorConfig, S3Config, SyncFlowConfig, NewSyncFlowSession, MockTokenProvider, MockTokenProvider, jitter_stays_within_bounds() (+19 more)
>>>>>>> Stashed changes

### Community 14 - "SessionCrud"
Cohesion: 0.19
Nodes (5): crud(), queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud

### Community 16 - "SessionsTable.svelte"
Cohesion: 0.18
Nodes (7): formatDuration(), formatTimestamp(), isActiveSession(), Props, { sessionId, details }, Props, { sessions }

<<<<<<< Updated upstream
### Community 17 - "src/error.rs"
Cohesion: 0.09
Nodes (5): MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant
=======
### Community 17 - "super"
Cohesion: 0.05
Nodes (19): ArtifactRequest, query_artifacts(), health(), health_returns_ok(), AppState, run_server(), MILLIS_PER_SEC, NANOS_PER_MILLI (+11 more)
>>>>>>> Stashed changes

### Community 18 - "artifacts_crud.rs"
Cohesion: 0.12
Nodes (11): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range(), transcript() (+3 more)

### Community 19 - "launcher/mod.rs"
Cohesion: 0.15
Nodes (5): LaunchResult, SessionOutcome, Canceled, Ended, Failed

### Community 20 - "ArtifactList.svelte"
Cohesion: 0.22
Nodes (8): Artifact, newestFirst(), { artifact }, isTranscript, Props, { artifacts, isLoading, error, hasQueried }, Props, sorted

### Community 21 - "RoomRegistry"
Cohesion: 0.12
Nodes (5): Dispatcher, Dispatcher<Q, R>, RoomGuard, RoomHandle, RoomRegistry

### Community 22 - "Docker"
Cohesion: 0.17
Nodes (11): Compose stack (`docker-compose.service-dev.yaml`), Configuration, Docker, Dockerfile, Mounts and volumes, Quick start, Redis credentials, Redis only (`docker-compose.redis-dev.yaml`) (+3 more)

<<<<<<< Updated upstream
### Community 23 - "FormField.svelte"
Cohesion: 0.18
Nodes (8): flowbite-svelte-icons, color, describedBy, {
		id,
		label,
		value = $bindable(''),
		type = 'text',
		placeholder,
		required = false,
		disabled = false,
		helper,
		error
	}, Props, email, shades, swatches

### Community 24 - "tests/config.rs"
Cohesion: 0.22
Nodes (8): defaults_apply_without_optional_sections(), device_comments_default_and_override(), logging_section_is_read(), parse(), partial_logging_section_uses_defaults(), participant_identity_default_and_override(), ROOT, TABLES

### Community 25 - "main.rs"
Cohesion: 0.07
Nodes (13): ArtifactRequest, query_artifacts(), AppState, run_server(), get_session_details_syncflow(), list_sessions(), Json, server_errors_hide_details() (+5 more)
=======
### Community 23 - "tests/config.rs"
Cohesion: 0.22
Nodes (8): defaults_apply_without_optional_sections(), device_comments_default_and_override(), logging_section_is_read(), parse(), partial_logging_section_uses_defaults(), participant_identity_default_and_override(), ROOT, TABLES

### Community 24 - "FormField.svelte"
Cohesion: 0.18
Nodes (8): flowbite-svelte-icons, color, describedBy, {
		id,
		label,
		value = $bindable(''),
		type = 'text',
		placeholder,
		required = false,
		disabled = false,
		helper,
		error
	}, Props, email, shades, swatches
>>>>>>> Stashed changes

### Community 26 - "session_listener.rs"
Cohesion: 0.31
Nodes (4): launch_failure_is_logged_but_continues(), listener(), malformed_message_is_skipped(), session_message_is_launched()

### Community 27 - "SyncFlow Artifacts"
Cohesion: 0.18
Nodes (10): Acknowledgments, API, Configuration, Development, Features, License, Project Layout, Quick Start (+2 more)

### Community 28 - "Syncflow Artifacts"
Cohesion: 0.20
Nodes (9): Binary, Commands, graphify, How it works, Layout, Rules, Stream Mode Architecture, Syncflow Artifacts (+1 more)

### Community 29 - "compilerOptions"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 30 - "Design system"
Cohesion: 0.20
Nodes (9): Accessibility, Color, Components, Design system, Layers, Spacing & layout, Typography, What the checker blocks (+1 more)

### Community 31 - "TranscriptRenderer.svelte"
Cohesion: 0.22
Nodes (6): svelte, renderers, { artifact }, confidencePercent, formattedTime, Props

### Community 32 - "SyncFlow Artifacts Web UI"
Cohesion: 0.29
Nodes (6): API Types, Development, Project Structure, Scripts, Stack, SyncFlow Artifacts Web UI

### Community 33 - "backend.md"
Cohesion: 0.25
Nodes (7): Async and tasks, Documentation, Errors, External systems, Logging, Style, Testing

### Community 42 - "package.json"
Cohesion: 0.05
Nodes (41): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, globals, prettier, prettier-plugin-svelte (+33 more)

## Knowledge Gaps
- **229 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `RedisClient`, `TRANSCRIPT_FIXTURE` (+224 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 379 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

<<<<<<< Updated upstream
- **Why does `AppError` connect `AppError` to `dispatcher_launcher.rs`, `InProcessSessionQueue`, `RoomLauncher`, `process_launcher.rs`, `ClientError`, `SyncFlowError`, `TrackedLauncher<L>`, `src/error.rs`, `artifacts_crud.rs`, `launcher/mod.rs`, `main.rs`, `session_listener.rs`?**
  _High betweenness centrality (0.122) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _229 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `common/models.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0549645390070922 - nodes in this community are weakly interconnected._
- **Why does `ClientError` connect `ClientError` to `src/error.rs`, `artifacts_crud.rs`, `SessionCrud`, `AppError`?**
=======
- **Why does `AppError` connect `AppError` to `dispatcher_launcher.rs`, `InProcessSessionQueue`, `RoomLauncher`, `process_launcher.rs`, `ClientError`, `SyncFlowError`, `TrackedLauncher<L>`, `super`, `artifacts_crud.rs`, `launcher/mod.rs`, `session_listener.rs`?**
  _High betweenness centrality (0.125) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _229 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `common/models.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05357142857142857 - nodes in this community are weakly interconnected._
- **Why does `ClientError` connect `ClientError` to `AppError`, `artifacts_crud.rs`, `SessionCrud`?**
>>>>>>> Stashed changes
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Should `devDependencies` be split into smaller, more focused modules?**
  _Cohesion score 0.08333333333333333 - nodes in this community are weakly interconnected._
- **Why does `flowbite-svelte` connect `flowbite-svelte` to `[sessionId]/+page.svelte`, `package.json`, `SessionsTable.svelte`, `ArtifactList.svelte`, `FormField.svelte`, `TranscriptRenderer.svelte`?**
  _High betweenness centrality (0.028) - this node is a cross-community bridge._
- **Should `dispatcher_launcher.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07317073170731707 - nodes in this community are weakly interconnected._