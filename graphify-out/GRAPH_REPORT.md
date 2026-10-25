# Graph Report - syncflow-artifacts  (2026-10-25)

## Corpus Check
- 137 files · ~57,487 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: (none) 6, .example 1, .conf 1)

## Summary
- 1363 nodes · 2589 edges · 83 communities (63 shown, 20 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 58 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e7f2c6e4`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- stream_launcher.rs
- common/config.rs
- stream.rs
- artifacts_crud.rs
- SyncFlowError
- launcher/mod.rs
- artifact-socket.spec.ts
- redis/client.rs
- RoomRegistry
- ArtifactQueryPanel.svelte
- InProcessSessionQueue
- process_launcher.rs
- artifacts_ws.py
- Frontend Dev Tooling
- orchestrator.rs
- types.ts
- WsConsole.svelte
- ws/mod.rs
- flowbite-svelte
- monitor_ws.rs
- crate
- super
- package.json
- flowbite-svelte
- SessionCrud
- check-design.mjs
- keys.rs
- common/models.rs
- client.ts
- MonitorHub
- NewSessionMessage
- scripts
- transcripts.rs
- ClientError
- TranscriptArtifact
- Prepare ECS task definitions (per-role jq templating)
- HasArtifactMeta
- Artifact
- SyncFlowConfig
- SessionStatus
- Room Task
- Design System Guide
- compilerOptions
- session_listener.rs
- ArtifactKind
- .run_once
- eslint.config.js
- AppState
- room_runner.rs
- Querying it
- Orchestrator
- AppError
- DispatcherLauncher<R, T>
- monitor.rs
- BaseArtifact
- Changes
- artifact-socket.ts
- tests/config.rs
- dispatcher_launcher.rs
- prettier.config.js
- +layout.ts
- app.d.ts
- Svelte Logo Favicon
- .claude/CLAUDE.md (graphify skill pointer)
- CLAUDE.md project instructions
- syncflow-artifacts
- Docker README
- SessionsTable.svelte
- TestDataCard.svelte
- Backend Rules
- FormField.svelte
- README.md
- ArtifactQueryForm.svelte
- SessionQueue
- query_artifacts
- Query API server
- StatusBadge.svelte
- vitest

## God Nodes (most connected - your core abstractions)
1. `ClientError` - 64 edges
2. `AppError` - 58 edges
3. `flowbite-svelte` - 25 edges
4. `RedisClient` - 23 edges
5. `AppState` - 22 edges
6. `SyncFlowError` - 21 edges
7. `NewSessionMessage` - 21 edges
8. `SessionCrud` - 20 edges
9. `MonitorHub` - 20 edges
10. `Artifact` - 17 edges

## Surprising Connections (you probably didn't know these)
- `2. Write path: inline `XADD` in `fetch_artifacts` (`src/api/artifacts.rs:18`)` --references--> `ApiEvent`  [INFERRED]
  mirror.md → web/src/lib/api/bindings/ApiEvent.ts
- `1. Types: new `src/monitor/` module (`mod.rs`, `event.rs`, `hub.rs`, `follower.rs`)` --references--> `ApiEvent`  [INFERRED]
  mirror.md → web/src/lib/api/bindings/ApiEvent.ts
- `1. Types: new `src/monitor/` module (`mod.rs`, `event.rs`, `hub.rs`, `follower.rs`)` --references--> `ArtifactRequest`  [INFERRED]
  mirror.md → web/src/lib/api/bindings/ArtifactRequest.ts
- `Design System Rules` --references--> `flowbite-svelte`  [EXTRACTED]
  .claude/rules/design-system.md → web/package.json
- `1. Types: new `src/monitor/` module (`mod.rs`, `event.rs`, `hub.rs`, `follower.rs`)` --references--> `MonitorMessage`  [INFERRED]
  mirror.md → web/src/lib/api/bindings/MonitorMessage.ts

## Import Cycles
- 1-file cycle: `src/syncflow/session_listener.rs -> src/syncflow/session_listener.rs`
- 2-file cycle: `src/launcher/mod.rs -> src/syncflow/session_listener.rs -> src/launcher/mod.rs`
- 2-file cycle: `src/redis/client.rs -> src/redis/keys.rs -> src/redis/client.rs`

## Hyperedges (group relationships)
- **RoomLauncher launch modes** — docs_architecture_roomlauncher, dispatcherlauncher, processlauncher, streamlauncher, docs_architecture_ecs [EXTRACTED 1.00]
- **Stream mode session distribution (XADD/XREADGROUP)** — streamlauncher, docs_architecture_sessions_stream, docs_architecture_stream_worker, docs_architecture_session_status_flow [EXTRACTED 1.00]
- **Per-role ECS staging deployment from one image** — workflows_ecs_deploy_ecr_image, workflows_ecs_deploy_taskdef_json, workflows_ecs_deploy_app_http_service, workflows_ecs_deploy_app_orchestrator_service, workflows_ecs_deploy_app_stream_worker_service [EXTRACTED 1.00]
- **Design system layers** — web_docs_design_system_design_tokens, ref_flowbite_svelte, web_docs_design_system_ui_wrappers, web_docs_design_system_check_design, web_docs_design_system_design_route [EXTRACTED 1.00]
- **Launch modes behind RoomLauncher trait** — claude_room_launcher_trait, claude_dispatcher_mode, claude_process_mode, claude_stream_mode, claude_ecs_mode [EXTRACTED 1.00]
- **Session to Artifact ingest pipeline** — claude_rabbitmq_consumer, claude_listener_orchestrator, claude_room_task, claude_topic_subscription, claude_artifact, readme_participant_artifact_index [INFERRED 0.85]
- **Artifact ingest-to-query pipeline** — docs_architecture_livekit_room, claude_room_task, docs_architecture_redis, docs_architecture_query_api, docs_architecture_sveltekit_frontend [INFERRED 0.85]

## Communities (83 total, 20 thin omitted)

### Community 0 - "stream_launcher.rs"
Cohesion: 0.17
Nodes (7): StreamConfig, create_test_client(), StreamLauncher, test_launch_publishes_to_stream(), test_launch_records_queued_status(), test_launch_skips_duplicate_active_session(), test_stream_config()

### Community 1 - "common/config.rs"
Cohesion: 0.07
Nodes (28): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level() (+20 more)

### Community 2 - "stream.rs"
Cohesion: 0.18
Nodes (11): ClaimedSession, create_test_client(), DEFAULT_CONSUMER_GROUP, DEFAULT_STREAM_KEY, SessionStream, StreamDiagnostics, StreamSessionMessage, test_ensure_group_creates_group() (+3 more)

### Community 3 - "artifacts_crud.rs"
Cohesion: 0.13
Nodes (12): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), falls_back_to_timestamp_utc_when_track_start_missing(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range() (+4 more)

### Community 4 - "SyncFlowError"
Cohesion: 0.15
Nodes (6): SyncFlowError, Api, MissingEnvVar, MissingNotificationBinding, MissingServerUrl, SyncFlowTokenProvider

### Community 5 - "launcher/mod.rs"
Cohesion: 0.13
Nodes (8): ECS Launcher (planned), Stream (sessions:stream), LaunchResult, RoomLauncher, SessionOutcome, Canceled, Ended, Failed

### Community 6 - "artifact-socket.spec.ts"
Cohesion: 0.16
Nodes (8): ArtifactSocket, artifactSocketUrl(), SocketLike, artifact, FakeSocket, request, setup(), ApiError

### Community 7 - "redis/client.rs"
Cohesion: 0.15
Nodes (11): create_connection(), DEFAULT_TTL, KeyTtl, Default, Persist, Seconds, test_put_json_indexed_and_get_entries_between(), test_put_json_indexed_persist_clears_expiry() (+3 more)

### Community 8 - "RoomRegistry"
Cohesion: 0.12
Nodes (5): Dispatcher, Dispatcher<Q, R>, RoomGuard, RoomHandle, RoomRegistry

### Community 9 - "ArtifactQueryPanel.svelte"
Cohesion: 0.12
Nodes (22): queryArtifacts(), artifactsFilename(), downloadJson(), filenameSafe(), formatBound(), newestFirst(), { artifacts, isLoading, error, hasQueried, ondownload }, Props (+14 more)

### Community 10 - "InProcessSessionQueue"
Cohesion: 0.16
Nodes (8): Claim, ClaimToken, InProcess, NewSyncFlowSession, InProcessSessionQueue, QueueError, Backend, Closed

### Community 11 - "process_launcher.rs"
Cohesion: 0.12
Nodes (8): MockTokenProvider, ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm()

### Community 12 - "artifacts_ws.py"
Cohesion: 0.05
Nodes (20): ArtifactsListener, main(), on_recv_message(), send_queries(), QuerySender, ws_url(), Closing the connection, Error reply (+12 more)

### Community 13 - "Frontend Dev Tooling"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 14 - "orchestrator.rs"
Cohesion: 0.14
Nodes (7): jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), SEC, deregister_device(), ProjectClient

### Community 15 - "types.ts"
Cohesion: 0.14
Nodes (13): ApiEvent, ArtifactKind, BaseArtifact, RequestOrigin, SessionDetails, SessionParticipant, SessionRecord, SessionStatus (+5 more)

### Community 16 - "WsConsole.svelte"
Cohesion: 0.12
Nodes (13): burst, burstInput, delayError, delayInput, delayMs, endDate, isOpen, Props (+5 more)

### Community 17 - "ws/mod.rs"
Cohesion: 0.20
Nodes (8): dispatch_loop(), effective_delay(), handle_socket(), QueuedRequest, read_loop(), reply(), run_job(), write_loop()

### Community 18 - "flowbite-svelte"
Cohesion: 0.18
Nodes (6): flowbite-svelte, { children }, { data }, hasNoSessions, { data }, { data }

### Community 19 - "monitor_ws.rs"
Cohesion: 0.06
Nodes (32): await_shutdown(), main(), run(), generate_worker_id(), run(), assert_quiet(), clients_of_one_session_share_a_follower_per_replica(), CONFIG_FIXTURE (+24 more)

### Community 20 - "crate"
Cohesion: 0.18
Nodes (8): get_latest_session(), get_session_details_syncflow(), LATEST_SESSION_CACHE_CONTROL, list_sessions(), LogFormat, Compact, Json, Pretty

### Community 21 - "super"
Cohesion: 0.06
Nodes (29): health(), health_returns_ok(), MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant, delay_is_optional() (+21 more)

### Community 22 - "package.json"
Cohesion: 0.10
Nodes (19): flowbite, prettier, prettier-plugin-svelte, prettier-plugin-tailwindcss, svelte-check, @sveltejs/adapter-static, @sveltejs/kit, @sveltejs/vite-plugin-svelte (+11 more)

### Community 23 - "flowbite-svelte"
Cohesion: 0.13
Nodes (11): svelte, { artifact }, isTranscript, Props, { artifact }, Props, renderers, { artifact } (+3 more)

### Community 24 - "SessionCrud"
Cohesion: 0.18
Nodes (7): crud(), latest_active_session_is_newest_with_a_record(), LATEST_SESSION_CANDIDATES, queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud

### Community 25 - "check-design.mjs"
Cohesion: 0.13
Nodes (9): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, walk() (+1 more)

### Community 26 - "keys.rs"
Cohesion: 0.19
Nodes (8): api_events_key(), artifact_index_key(), artifact_key(), session_key(), session_keys_share_one_hash_tag(), session_tag(), SESSIONS_ACTIVE_KEY, SESSIONS_ALL_KEY

### Community 28 - "client.ts"
Cohesion: 0.22
Nodes (8): apiGet(), getSessionDetails(), listSessions(), load(), csr, load(), prerender, prerender

### Community 29 - "MonitorHub"
Cohesion: 0.06
Nodes (20): MonitorConfig, MAX_BACKOFF, MIN_BACKOFF, parse_event(), READ_COUNT, READ_TIMEOUT_MARGIN, rebuild(), run() (+12 more)

### Community 30 - "NewSessionMessage"
Cohesion: 0.16
Nodes (4): TrackedLauncher, TrackedLauncher<L>, ClonableNewSessionMessage, NewSessionMessage

### Community 31 - "scripts"
Cohesion: 0.15
Nodes (13): scripts, build, check, check:design, check:watch, dev, format, lint (+5 more)

### Community 32 - "transcripts.rs"
Cohesion: 0.10
Nodes (29): args(), ARTIFACTS_PER_PARTICIPANT, DEFAULT_RNG_SEED, DEFAULT_SESSION_ID, DEFAULT_START, defaults_match_test_session(), parse_args(), parse_start() (+21 more)

### Community 33 - "ClientError"
Cohesion: 0.15
Nodes (7): RedisConfig, build_redis_url(), ClientError, CrossSlot, InvalidKeyComponent, Redis, RedisClient

### Community 35 - "Prepare ECS task definitions (per-role jq templating)"
Cohesion: 0.13
Nodes (17): Dispatcher launch mode (in-process tokio), ECS launch mode (Fargate, planned), Launch mode, Listener Orchestrator, Process launch mode (subprocess room), RabbitMQ session consumer, Session status flow (Queued/Launching/Running/Stopped/Failed), stream-worker subcommand (+9 more)

### Community 38 - "SyncFlowConfig"
Cohesion: 0.22
Nodes (7): SyncFlowConfig, DeviceRegistration, get_session_details(), register_device(), SessionNotificationBinding, RabbitMqParams, SyncFlowSessionListener

### Community 39 - "SessionStatus"
Cohesion: 0.25
Nodes (8): SessionRecord, SessionStatus, Failed, Launched, Launching, Queued, Running, Stopped

### Community 40 - "Room Task"
Cohesion: 0.16
Nodes (14): Room Task, Topic subscription, ArtifactHandler, Binary Modes (server, orchestrator, room, stream-worker), Syncflow Artifacts Architecture Diagram, LiveKit Room, Query API (Axum), Redis (+6 more)

### Community 41 - "Design System Guide"
Cohesion: 0.18
Nodes (16): Design System Rules, Frontend Rules, API client (#lib/api/client.ts), API types (#lib/api/types.ts), SvelteKit static SPA (web/build), ui-component Skill, flowbite-svelte-icons, Design System Guide (+8 more)

### Community 42 - "compilerOptions"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 43 - "session_listener.rs"
Cohesion: 0.17
Nodes (5): launch_failure_is_logged_but_continues(), listener(), malformed_message_is_skipped(), MockLauncher, session_message_is_launched()

### Community 45 - ".run_once"
Cohesion: 0.20
Nodes (8): ConsumerExit, CancelledByUser, StreamEnded, SyncFlowSessionListener<L>, SyncFlowSessionListenerError, AMQP, Io, QueueNotDeclared

### Community 46 - "eslint.config.js"
Cohesion: 0.22
Nodes (7): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, globals, typescript-eslint, gitignorePath

### Community 47 - "AppState"
Cohesion: 0.16
Nodes (5): AppState, router(), run_server(), ClientIp, ws_handler()

### Community 48 - "room_runner.rs"
Cohesion: 0.13
Nodes (8): MockRoomRunner, LivekitRoomRunner, LivekitRoomRunner<H>, RoomOutcome, Canceled, Ended, Failed, RoomRunner

### Community 49 - "Querying it"
Cohesion: 0.20
Nodes (10): HTTP, Locally, or from inside the VPC, Querying it, Request format, Running it, Staging (on orchestrator start), Test data, Web UI (+2 more)

### Community 50 - "Orchestrator"
Cohesion: 0.47
Nodes (6): Launcher Select, Orchestrator, RabbitMQ (Sessions), Session Listener, SyncFlow API, Token Provider

### Community 51 - "AppError"
Cohesion: 0.11
Nodes (15): AppError, Artifacts, Config, InvalidWsMessage, Io, Launch, Logging, MonitorDisabled (+7 more)

### Community 52 - "DispatcherLauncher<R, T>"
Cohesion: 0.18
Nodes (4): DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, test_dispatcher_processes_sessions(), test_launch_enqueues_session()

### Community 53 - "monitor.rs"
Cohesion: 0.18
Nodes (5): lagged_frame(), lagged_frame_reports_missed_count(), mirror(), monitor_ws_handler(), MonitorQuery

### Community 55 - "Changes"
Cohesion: 0.14
Nodes (14): 1. Types: new `src/monitor/` module (`mod.rs`, `event.rs`, `hub.rs`, `follower.rs`), 2. Write path: inline `XADD` in `fetch_artifacts` (`src/api/artifacts.rs:18`), 3. MonitorHub and follower (`hub.rs`, `follower.rs`): one follower per watched session per replica, 4. Mirror endpoint `GET /api/monitor/ws?session_id=S` (`src/api/monitor.rs`), 5. Edge client contract (document in README; reference client out of scope), 6. Wiring, config, errors, 7. Docs, Changes (+6 more)

### Community 56 - "artifact-socket.ts"
Cohesion: 0.22
Nodes (8): ArtifactSocketOptions, Pending, SentRequest, SocketStatus, Artifact, ArtifactRequest, PacketEntry, WsConsoleState

### Community 57 - "tests/config.rs"
Cohesion: 0.21
Nodes (9): defaults_apply_without_optional_sections(), device_comments_default_and_override(), logging_section_is_read(), parse(), partial_logging_section_uses_defaults(), participant_identity_default_and_override(), ROOT, TABLES (+1 more)

### Community 58 - "dispatcher_launcher.rs"
Cohesion: 0.19
Nodes (3): DispatcherLauncher, MockTokenProvider, SessionTokenProvider

### Community 70 - "Docker README"
Cohesion: 0.39
Nodes (7): x-syncflow-base anchor, Docker README, config.dev.toml mount, Multi-stage Dockerfile (rust-builder/web-builder/runtime), LLVM/Clang toolchain for LiveKit WebRTC, redis.conf template (ACL, AOF), RedisInsight

### Community 71 - "SessionsTable.svelte"
Cohesion: 0.22
Nodes (7): formatDuration(), formatTimestamp(), isActiveSession(), Props, { sessionId, details }, Props, { sessions }

### Community 73 - "TestDataCard.svelte"
Cohesion: 0.33
Nodes (7): TEST_PARTICIPANTS, TEST_SESSION_ID, TEST_SESSION_START, { participantId = $bindable() }, Props, participantId, participantId

### Community 74 - "Backend Rules"
Cohesion: 0.18
Nodes (7): Artifact (inference model datachannel message), Backend Rules, AppError via thiserror (src/errors.rs), docs/architecture.excalidraw, ElastiCache Serverless / cluster-mode Redis, Per-participant artifact ZSET index, sessions:stream Redis Stream

### Community 75 - "FormField.svelte"
Cohesion: 0.20
Nodes (7): color, describedBy, {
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

### Community 76 - "README.md"
Cohesion: 0.40
Nodes (3): Session (SyncFlow session / LiveKit room), NSF Grant DRL-2112635, SyncFlow (oele-isis-vanderbilt)

### Community 77 - "ArtifactQueryForm.svelte"
Cohesion: 0.20
Nodes (6): { id, label, value = $bindable(null), helper }, inputValue, Props, canSubmit, {
		participantId = $bindable(),
		startDate = $bindable(),
		endDate = $bindable(),
		isLoading,
		onquery,
		submitLabel = 'Query Artifacts',
		disabled = false,
		children
	}, Props

### Community 79 - "query_artifacts"
Cohesion: 0.39
Nodes (3): ArtifactRequest, fetch_artifacts(), query_artifacts()

### Community 80 - "Query API server"
Cohesion: 0.25
Nodes (5): Query API server, APP__ env var config override, HTTP query API (/api/sessions, /api/artifacts), ECS service app-http (server, 2 tasks), CONFIG_TOML secret injection

### Community 81 - "StatusBadge.svelte"
Cohesion: 0.40
Nodes (4): color, colorMap, Props, { status }

## Knowledge Gaps
- **284 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `LATEST_SESSION_CACHE_CONTROL`, `Artifacts` (+279 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 514 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Sending and receiving independently` connect `artifacts_ws.py` to `artifact-socket.spec.ts`?**
  _High betweenness centrality (0.299) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _284 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `common/config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06567992599444958 - nodes in this community are weakly interconnected._
- **Why does `AppError` connect `AppError` to `stream_launcher.rs`, `common/config.rs`, `artifacts_crud.rs`, `SyncFlowError`, `launcher/mod.rs`, `InProcessSessionQueue`, `process_launcher.rs`, `orchestrator.rs`, `monitor_ws.rs`, `crate`, `super`, `NewSessionMessage`, `transcripts.rs`, `ClientError`, `session_listener.rs`, `DispatcherLauncher<R, T>`, `monitor.rs`, `dispatcher_launcher.rs`, `src/error.rs`, `query_artifacts`?**
  _High betweenness centrality (0.195) - this node is a cross-community bridge._
- **Should `artifacts_crud.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12903225806451613 - nodes in this community are weakly interconnected._
- **Should `launcher/mod.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13333333333333333 - nodes in this community are weakly interconnected._
- **Should `RoomRegistry` be split into smaller, more focused modules?**
  _Cohesion score 0.1206896551724138 - nodes in this community are weakly interconnected._