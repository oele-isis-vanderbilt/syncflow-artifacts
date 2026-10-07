# Graph Report - syncflow-artifacts  (2026-10-07)

## Corpus Check
- Corpus is ~38,285 words - fits in a single context window. You may not need a graph.

## Summary
- 905 nodes · 1660 edges · 55 communities (39 shown, 16 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 29 edges (avg confidence: 0.85)
- Token cost: 143,925 input · 0 output

## Community Hubs (Navigation)
- Project Docs & Concepts
- Orchestrator Polling & Backoff
- Artifact Data Models
- Errors & SyncFlow Client
- App Config Defaults
- UI Form & Layout Components
- Artifacts CRUD
- In-Process Dispatcher
- Redis Client & Connection
- Artifact List & Download
- Process Launcher
- Architecture Diagram
- Redis Session Stream
- Frontend Lint/Format Deps
- Stream Launcher
- Cluster-Safe Redis Keys
- Tracked Launcher
- RoomLauncher Trait
- In-Process Session Queue
- LiveKit Room Runner
- Session CRUD
- Exported API Types (TS)
- Web Package Dependencies
- Session Utils & Tables
- Design Rule Checker
- Frontend API Client
- API Session Models
- Dispatcher Launcher Generics
- Config Tests
- Web npm Scripts
- Axum Server & State
- Artifact Query Handlers
- AppError Variants
- TS Config
- Room Task & Stream Worker
- Dispatcher Launcher
- ESLint Config
- Artifact Renderers (Transcript)
- SessionQueue Trait
- Vite & Test Setup
- Main Entry & Shutdown
- Renderer Registry
- Logging Setup
- Error HTTP Responses
- Status Badge
- Prettier Config
- SPA Layout Settings
- App Type Declarations
- Svelte Favicon
- Crate Root

## God Nodes (most connected - your core abstractions)
1. `ClientError` - 52 edges
2. `AppError` - 45 edges
3. `SyncFlowError` - 21 edges
4. `NewSessionMessage` - 21 edges
5. `SessionCrud` - 19 edges
6. `flowbite-svelte` - 16 edges
7. `CLAUDE.md (project instructions)` - 16 edges
8. `TranscriptArtifact` - 15 edges
9. `InProcessSessionQueue` - 15 edges
10. `StreamLauncher` - 15 edges

## Surprising Connections (you probably didn't know these)
- `app.html (SvelteKit shell)` --implements--> `SvelteKit static SPA (web/build)`  [INFERRED]
  web/src/app.html → .claude/rules/frontend.md
- `Every Redis write sets a TTL` --rationale_for--> `Artifact`  [INFERRED]
  .claude/rules/backend.md → CLAUDE.md
- `parse()` --references--> `AppConfig`  [EXTRACTED]
  tests/config.rs → src/common/config.rs
- `Design System Rules` --references--> `Accessibility rules (labels, aria-label, focus rings)`  [EXTRACTED]
  .claude/rules/design-system.md → web/docs/design-system.md
- `Design System Rules` --references--> `Dark mode dark: pairing`  [EXTRACTED]
  .claude/rules/design-system.md → web/docs/design-system.md

## Import Cycles
- 1-file cycle: `src/syncflow/session_listener.rs -> src/syncflow/session_listener.rs`
- 2-file cycle: `src/launcher/mod.rs -> src/syncflow/session_listener.rs -> src/launcher/mod.rs`
- 2-file cycle: `src/redis/client.rs -> src/redis/keys.rs -> src/redis/client.rs`

## Hyperedges (group relationships)
- **Launch modes implementing RoomLauncher** — claude_dispatcher_mode, claude_process_mode, claude_stream_mode, claude_ecs_mode, claude_roomlauncher_trait [EXTRACTED 1.00]
- **Session to Artifact ingestion pipeline** — claude_rabbitmq_consumer, claude_listener_orchestrator, claude_room_task, claude_topic_subscription, claude_artifact, readme_redis_key_layout [EXTRACTED 1.00]
- **Design system layers** — web_docs_design_system_design_tokens, web_docs_design_system_flowbite_svelte, web_docs_design_system_ui_wrappers, web_docs_design_system_check_design, web_docs_design_system_design_route [EXTRACTED 1.00]
- **Stream mode session distribution (XADD/XREADGROUP)** — docs_architecture_stream, docs_architecture_sessions_stream, docs_architecture_stream_worker, docs_architecture_session_status_flow [EXTRACTED 1.00]
- **RoomLauncher launch modes** — docs_architecture_roomlauncher, docs_architecture_dispatcher, docs_architecture_process, docs_architecture_stream, docs_architecture_ecs [EXTRACTED 1.00]
- **Artifact ingest-to-query pipeline** — docs_architecture_livekit_room, docs_architecture_room_task, docs_architecture_redis, docs_architecture_query_api, docs_architecture_sveltekit_frontend [INFERRED 0.85]

## Communities (55 total, 16 thin omitted)

### Community 0 - "Project Docs & Concepts"
Cohesion: 0.06
Nodes (55): .claude/CLAUDE.md (graphify skill pointer), CLAUDE.md (project instructions), Artifact, config.toml / config.toml.example, Dispatcher Launch Mode, ECS Launch Mode (planned), graphify knowledge graph, Launch Mode (+47 more)

### Community 1 - "Orchestrator Polling & Backoff"
Cohesion: 0.07
Nodes (21): SyncFlowConfig, jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), SEC, deregister_device(), DeviceRegistration (+13 more)

### Community 2 - "Artifact Data Models"
Cohesion: 0.06
Nodes (18): Artifact, Transcript, ArtifactKind, Transcript, BaseArtifact, HasArtifactMeta, SessionRecord, SessionStatus (+10 more)

### Community 3 - "Errors & SyncFlow Client"
Cohesion: 0.07
Nodes (13): ConsumerExit, CancelledByUser, StreamEnded, launch_failure_is_logged_but_continues(), listener(), malformed_message_is_skipped(), MockLauncher, session_message_is_launched() (+5 more)

### Community 4 - "App Config Defaults"
Cohesion: 0.09
Nodes (20): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level() (+12 more)

### Community 5 - "UI Form & Layout Components"
Cohesion: 0.09
Nodes (18): flowbite-svelte, flowbite-svelte-icons, { id, label, value = $bindable(null), helper }, inputValue, Props, color, describedBy, {
		id,
		label,
		value = $bindable(''),
		type = 'text',
		placeholder,
		required = false,
		disabled = false,
		helper,
		error
	} (+10 more)

### Community 6 - "Artifacts CRUD"
Cohesion: 0.12
Nodes (11): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range(), transcript() (+3 more)

### Community 7 - "In-Process Dispatcher"
Cohesion: 0.12
Nodes (5): Dispatcher, Dispatcher<Q, R>, RoomGuard, RoomHandle, RoomRegistry

### Community 8 - "Redis Client & Connection"
Cohesion: 0.12
Nodes (9): RedisConfig, build_redis_url(), create_connection(), DEFAULT_TTL, RedisClient, test_put_json_indexed_and_get_entries_between(), test_put_json_indexed_rejects_cross_slot_keys(), test_redis_client_new() (+1 more)

### Community 9 - "Artifact List & Download"
Cohesion: 0.12
Nodes (21): Artifact, ArtifactRequest, artifactsFilename(), downloadJson(), filenameSafe(), formatBound(), newestFirst(), { artifacts, isLoading, error, hasQueried, ondownload } (+13 more)

### Community 10 - "Process Launcher"
Cohesion: 0.12
Nodes (8): MockTokenProvider, ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm()

### Community 11 - "Architecture Diagram"
Cohesion: 0.11
Nodes (24): ArtifactHandler, Binary Modes (server, orchestrator, room, stream-worker), Syncflow Artifacts Architecture Diagram, Dispatcher Launcher, ECS Launcher (planned), Launcher Select, LiveKit Room, Orchestrator (+16 more)

### Community 12 - "Redis Session Stream"
Cohesion: 0.18
Nodes (12): StreamConfig, ClaimedSession, create_test_client(), DEFAULT_CONSUMER_GROUP, DEFAULT_STREAM_KEY, SessionStream, StreamDiagnostics, StreamSessionMessage (+4 more)

### Community 13 - "Frontend Lint/Format Deps"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 14 - "Stream Launcher"
Cohesion: 0.20
Nodes (6): create_test_client(), StreamLauncher, test_launch_publishes_to_stream(), test_launch_records_queued_status(), test_launch_skips_duplicate_active_session(), test_stream_config()

### Community 15 - "Cluster-Safe Redis Keys"
Cohesion: 0.14
Nodes (11): ClientError, CrossSlot, InvalidKeyComponent, Redis, artifact_index_key(), artifact_key(), session_key(), session_keys_share_one_hash_tag() (+3 more)

### Community 16 - "Tracked Launcher"
Cohesion: 0.15
Nodes (4): TrackedLauncher, TrackedLauncher<L>, ClonableNewSessionMessage, NewSessionMessage

### Community 17 - "RoomLauncher Trait"
Cohesion: 0.14
Nodes (6): LaunchResult, RoomLauncher, SessionOutcome, Canceled, Ended, Failed

### Community 18 - "In-Process Session Queue"
Cohesion: 0.16
Nodes (8): Claim, ClaimToken, InProcess, NewSyncFlowSession, InProcessSessionQueue, QueueError, Backend, Closed

### Community 19 - "LiveKit Room Runner"
Cohesion: 0.14
Nodes (8): MockRoomRunner, LivekitRoomRunner, LivekitRoomRunner<H>, RoomOutcome, Canceled, Ended, Failed, RoomRunner

### Community 20 - "Session CRUD"
Cohesion: 0.22
Nodes (5): crud(), queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud

### Community 21 - "Exported API Types (TS)"
Cohesion: 0.24
Nodes (8): ArtifactKind, BaseArtifact, SessionDetails, SessionParticipant, SessionRecord, SessionStatus, TranscriptArtifact, WordInfo

### Community 22 - "Web Package Dependencies"
Cohesion: 0.12
Nodes (16): flowbite, prettier, prettier-plugin-svelte, prettier-plugin-tailwindcss, svelte-check, @sveltejs/vite-plugin-svelte, tailwindcss, @types/node (+8 more)

### Community 23 - "Session Utils & Tables"
Cohesion: 0.18
Nodes (7): formatDuration(), formatTimestamp(), isActiveSession(), Props, { sessionId, details }, Props, { sessions }

### Community 24 - "Design Rule Checker"
Cohesion: 0.13
Nodes (9): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, walk() (+1 more)

### Community 25 - "Frontend API Client"
Cohesion: 0.22
Nodes (10): ApiError, apiGet(), getSessionDetails(), listSessions(), queryArtifacts(), load(), csr, handleQuery() (+2 more)

### Community 26 - "API Session Models"
Cohesion: 0.19
Nodes (5): MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant

### Community 27 - "Dispatcher Launcher Generics"
Cohesion: 0.20
Nodes (4): DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, test_dispatcher_processes_sessions(), test_launch_enqueues_session()

### Community 28 - "Config Tests"
Cohesion: 0.22
Nodes (8): defaults_apply_without_optional_sections(), device_comments_default_and_override(), logging_section_is_read(), parse(), partial_logging_section_uses_defaults(), participant_identity_default_and_override(), ROOT, TABLES

### Community 29 - "Web npm Scripts"
Cohesion: 0.15
Nodes (13): scripts, build, check, check:design, check:watch, dev, format, lint (+5 more)

### Community 30 - "Axum Server & State"
Cohesion: 0.24
Nodes (4): AppState, run_server(), get_session_details_syncflow(), list_sessions()

### Community 32 - "AppError Variants"
Cohesion: 0.20
Nodes (9): AppError, Artifacts, Config, Io, Launch, Logging, Queue, Redis (+1 more)

### Community 33 - "TS Config"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 34 - "Room Task & Stream Worker"
Cohesion: 0.28
Nodes (3): run(), generate_worker_id(), run()

### Community 36 - "ESLint Config"
Cohesion: 0.22
Nodes (7): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, globals, typescript-eslint, gitignorePath

### Community 37 - "Artifact Renderers (Transcript)"
Cohesion: 0.22
Nodes (7): { artifact }, isTranscript, Props, { artifact }, confidencePercent, formattedTime, Props

### Community 39 - "Vite & Test Setup"
Cohesion: 0.29
Nodes (5): @sveltejs/adapter-static, @sveltejs/kit, @tailwindcss/vite, vitest, greet()

### Community 41 - "Renderer Registry"
Cohesion: 0.29
Nodes (4): svelte, { artifact }, Props, renderers

### Community 44 - "Status Badge"
Cohesion: 0.40
Nodes (4): color, colorMap, Props, { status }

## Knowledge Gaps
- **197 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `RedisClient`, `TRANSCRIPT_FIXTURE` (+192 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 342 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppError` connect `AppError Variants` to `Orchestrator Polling & Backoff`, `Errors & SyncFlow Client`, `Dispatcher Launcher`, `Artifacts CRUD`, `Main Entry & Shutdown`, `Logging Setup`, `Error HTTP Responses`, `Process Launcher`, `Stream Launcher`, `Cluster-Safe Redis Keys`, `Tracked Launcher`, `RoomLauncher Trait`, `In-Process Session Queue`, `Dispatcher Launcher Generics`, `Axum Server & State`, `Artifact Query Handlers`?**
  _High betweenness centrality (0.117) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _197 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Project Docs & Concepts` be split into smaller, more focused modules?**
  _Cohesion score 0.05583972719522592 - nodes in this community are weakly interconnected._
- **Why does `ClientError` connect `Cluster-Safe Redis Keys` to `AppError Variants`, `Errors & SyncFlow Client`, `Artifacts CRUD`, `Redis Client & Connection`, `Redis Session Stream`, `Stream Launcher`, `Session CRUD`, `API Session Models`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Should `Orchestrator Polling & Backoff` be split into smaller, more focused modules?**
  _Cohesion score 0.06936026936026936 - nodes in this community are weakly interconnected._
- **Why does `flowbite-svelte` connect `UI Form & Layout Components` to `Artifact Renderers (Transcript)`, `Artifact List & Download`, `Renderer Registry`, `Status Badge`, `Web Package Dependencies`, `Session Utils & Tables`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Should `Artifact Data Models` be split into smaller, more focused modules?**
  _Cohesion score 0.056429232192414434 - nodes in this community are weakly interconnected._