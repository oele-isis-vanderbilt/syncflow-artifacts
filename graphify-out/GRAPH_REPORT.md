# Graph Report - syncflow-artifacts  (2026-10-19)

## Corpus Check
- 124 files · ~49,208 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: (none) 6, .example 1, .conf 1)

## Summary
- 1172 nodes · 2182 edges · 81 communities (59 shown, 22 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 47 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `badc39d8`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- stream_launcher.rs
- common/config.rs
- stream.rs
- artifacts_crud.rs
- dispatcher_launcher.rs
- launcher/mod.rs
- artifact-socket.spec.ts
- redis/client.rs
- RoomRegistry
- ArtifactQueryPanel.svelte
- InProcessSessionQueue
- process_launcher.rs
- artifacts_ws.py
- Frontend Dev Tooling
- session_listener.rs
- types.ts
- WsConsole.svelte
- ws_artifacts.rs
- flowbite-svelte
- AppError
- crate
- super
- package.json
- flowbite-svelte
- SessionCrud
- check-design.mjs
- keys.rs
- common/models.rs
- [sessionId]/+page.ts
- LaunchResult
- NewSessionMessage
- scripts
- transcripts.rs
- ClientError
- TranscriptArtifact
- Prepare ECS task definitions (per-role jq templating)
- HasArtifactMeta
- Artifact
- tests/config.rs
- SessionStatus
- Room Task
- Design System Guide
- compilerOptions
- TestDataCard.svelte
- ArtifactKind
- DispatcherLauncher<R, T>
- eslint.config.js
- SessionsTable.svelte
- room_runner.rs
- Querying it
- SessionQueue
- vitest
- FormField.svelte
- LogFormat
- BaseArtifact
- LaunchMode
- ArtifactQueryForm.svelte
- artifact-socket.ts
- stream_worker.rs
- prettier.config.js
- +layout.ts
- app.d.ts
- Svelte Logo Favicon
- .claude/CLAUDE.md (graphify skill pointer)
- CLAUDE.md project instructions
- syncflow-artifacts
- Docker README
- Launch mode
- AppConfig
- RoomLauncher
- Artifact (inference model datachannel message)
- Backend Rules
- README.md
- query_artifacts
- WsConsoleState
- StatusBadge.svelte
- HTTP query API (/api/sessions, /api/artifacts)

## God Nodes (most connected - your core abstractions)
1. `ClientError` - 55 edges
2. `AppError` - 53 edges
3. `flowbite-svelte` - 25 edges
4. `SyncFlowError` - 21 edges
5. `NewSessionMessage` - 21 edges
6. `SessionCrud` - 19 edges
7. `TranscriptArtifact` - 16 edges
8. `RedisClient` - 16 edges
9. `Artifact` - 16 edges
10. `AppState` - 15 edges

## Surprising Connections (you probably didn't know these)
- `Design System Rules` --references--> `flowbite-svelte`  [EXTRACTED]
  .claude/rules/design-system.md → web/package.json
- `ECS service app-stream-worker (2 tasks)` --semantically_similar_to--> `ECS launch mode (Fargate, planned)`  [INFERRED] [semantically similar]
  .github/workflows/ecs-deploy.yaml → CLAUDE.md
- `Room Task` --references--> `ArtifactHandler`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --calls--> `LiveKit Room`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --references--> `RoomRunner`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png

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

## Communities (81 total, 22 thin omitted)

### Community 0 - "stream_launcher.rs"
Cohesion: 0.20
Nodes (6): create_test_client(), StreamLauncher, test_launch_publishes_to_stream(), test_launch_records_queued_status(), test_launch_skips_duplicate_active_session(), test_stream_config()

### Community 1 - "common/config.rs"
Cohesion: 0.17
Nodes (7): default_block_timeout(), default_consumer_group(), default_stream_key(), default_ws_delay_ms(), default_ws_max_delay_ms(), default_ws_max_in_flight(), default_ws_queue_capacity()

### Community 2 - "stream.rs"
Cohesion: 0.20
Nodes (12): StreamConfig, ClaimedSession, create_test_client(), DEFAULT_CONSUMER_GROUP, DEFAULT_STREAM_KEY, SessionStream, StreamDiagnostics, StreamSessionMessage (+4 more)

### Community 3 - "artifacts_crud.rs"
Cohesion: 0.12
Nodes (11): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range(), transcript() (+3 more)

### Community 4 - "dispatcher_launcher.rs"
Cohesion: 0.18
Nodes (5): DispatcherLauncher, DispatcherLauncher<LivekitRoomRunner<H>, T>, MockTokenProvider, test_dispatcher_processes_sessions(), test_launch_enqueues_session()

### Community 5 - "launcher/mod.rs"
Cohesion: 0.20
Nodes (8): Syncflow Artifacts Architecture Diagram, ECS Launcher (planned), Launcher Select, Orchestrator, RabbitMQ (Sessions), Session Listener, SyncFlow API, Token Provider

### Community 6 - "artifact-socket.spec.ts"
Cohesion: 0.16
Nodes (8): ArtifactSocket, artifactSocketUrl(), SocketLike, artifact, FakeSocket, request, setup(), ApiError

### Community 7 - "redis/client.rs"
Cohesion: 0.18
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
Cohesion: 0.05
Nodes (15): MockTokenProvider, ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm() (+7 more)

### Community 12 - "artifacts_ws.py"
Cohesion: 0.06
Nodes (18): ArtifactsListener, main(), on_recv_message(), send_queries(), QuerySender, ws_url(), Error reply, Following a live session (+10 more)

### Community 13 - "Frontend Dev Tooling"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 14 - "session_listener.rs"
Cohesion: 0.06
Nodes (26): SyncFlowConfig, jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), SEC, deregister_device(), DeviceRegistration (+18 more)

### Community 15 - "types.ts"
Cohesion: 0.18
Nodes (10): ArtifactKind, BaseArtifact, SessionDetails, SessionParticipant, SessionRecord, SessionStatus, TranscriptArtifact, WordInfo (+2 more)

### Community 16 - "WsConsole.svelte"
Cohesion: 0.12
Nodes (13): burst, burstInput, delayError, delayInput, delayMs, endDate, isOpen, Props (+5 more)

### Community 17 - "ws_artifacts.rs"
Cohesion: 0.06
Nodes (24): AppState, router(), run_server(), dispatch_loop(), effective_delay(), handle_socket(), QueuedRequest, read_loop() (+16 more)

### Community 18 - "flowbite-svelte"
Cohesion: 0.18
Nodes (5): { children }, { data }, hasNoSessions, { data }, { data }

### Community 19 - "AppError"
Cohesion: 0.12
Nodes (13): AppError, Artifacts, Config, InvalidWsMessage, Io, Launch, Logging, Queue (+5 more)

### Community 20 - "crate"
Cohesion: 0.22
Nodes (4): get_session_details_syncflow(), list_sessions(), Json, get_session_details()

### Community 21 - "super"
Cohesion: 0.09
Nodes (18): health(), health_returns_ok(), MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant, delay_is_optional() (+10 more)

### Community 22 - "package.json"
Cohesion: 0.12
Nodes (16): flowbite, prettier, prettier-plugin-svelte, prettier-plugin-tailwindcss, svelte-check, @sveltejs/vite-plugin-svelte, tailwindcss, @types/node (+8 more)

### Community 23 - "flowbite-svelte"
Cohesion: 0.13
Nodes (12): flowbite-svelte, svelte, { artifact }, isTranscript, Props, { artifact }, Props, renderers (+4 more)

### Community 24 - "SessionCrud"
Cohesion: 0.19
Nodes (5): crud(), queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud

### Community 25 - "check-design.mjs"
Cohesion: 0.13
Nodes (9): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, walk() (+1 more)

### Community 26 - "keys.rs"
Cohesion: 0.19
Nodes (7): artifact_index_key(), artifact_key(), session_key(), session_keys_share_one_hash_tag(), session_tag(), SESSIONS_ACTIVE_KEY, SESSIONS_ALL_KEY

### Community 28 - "[sessionId]/+page.ts"
Cohesion: 0.19
Nodes (8): apiGet(), getSessionDetails(), listSessions(), load(), csr, load(), prerender, prerender

### Community 29 - "LaunchResult"
Cohesion: 0.29
Nodes (5): LaunchResult, SessionOutcome, Canceled, Ended, Failed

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
Cohesion: 0.19
Nodes (13): Listener Orchestrator, Query API server, RabbitMQ session consumer, ECS Deploy Workflow (staging), ECS service app-http (server, 2 tasks), ECS service app-orchestrator (1 task), AWS OIDC role assumption, build-and-deploy job (+5 more)

### Community 38 - "tests/config.rs"
Cohesion: 0.21
Nodes (9): defaults_apply_without_optional_sections(), device_comments_default_and_override(), logging_section_is_read(), parse(), partial_logging_section_uses_defaults(), participant_identity_default_and_override(), ROOT, TABLES (+1 more)

### Community 39 - "SessionStatus"
Cohesion: 0.25
Nodes (8): SessionRecord, SessionStatus, Failed, Launched, Launching, Queued, Running, Stopped

### Community 40 - "Room Task"
Cohesion: 0.17
Nodes (14): Room Task, Topic subscription, ArtifactHandler, Binary Modes (server, orchestrator, room, stream-worker), LiveKit Room, Query API (Axum), Redis, Redis Artifacts (+6 more)

### Community 41 - "Design System Guide"
Cohesion: 0.16
Nodes (18): Design System Rules, Frontend Rules, API client (#lib/api/client.ts), API types (#lib/api/types.ts), SvelteKit static SPA (web/build), ui-component Skill, Multi-stage Dockerfile (rust-builder/web-builder/runtime), LLVM/Clang toolchain for LiveKit WebRTC (+10 more)

### Community 42 - "compilerOptions"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 43 - "TestDataCard.svelte"
Cohesion: 0.33
Nodes (7): TEST_PARTICIPANTS, TEST_SESSION_ID, TEST_SESSION_START, { participantId = $bindable() }, Props, participantId, participantId

### Community 46 - "eslint.config.js"
Cohesion: 0.22
Nodes (7): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, globals, typescript-eslint, gitignorePath

### Community 47 - "SessionsTable.svelte"
Cohesion: 0.22
Nodes (7): formatDuration(), formatTimestamp(), isActiveSession(), Props, { sessionId, details }, Props, { sessions }

### Community 48 - "room_runner.rs"
Cohesion: 0.13
Nodes (8): MockRoomRunner, LivekitRoomRunner, LivekitRoomRunner<H>, RoomOutcome, Canceled, Ended, Failed, RoomRunner

### Community 49 - "Querying it"
Cohesion: 0.20
Nodes (10): HTTP, Locally, or from inside the VPC, Querying it, Request format, Running it, Staging (on orchestrator start), Test data, Web UI (+2 more)

### Community 51 - "vitest"
Cohesion: 0.29
Nodes (5): @sveltejs/adapter-static, @sveltejs/kit, @tailwindcss/vite, vitest, greet()

### Community 52 - "FormField.svelte"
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

### Community 53 - "LogFormat"
Cohesion: 0.22
Nodes (7): default_log_format(), default_log_level(), LogFormat, Compact, Pretty, LoggingConfig, init()

### Community 55 - "LaunchMode"
Cohesion: 0.20
Nodes (9): default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), LaunchMode, Dispatcher, Ecs, Process, Stream (+1 more)

### Community 56 - "ArtifactQueryForm.svelte"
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

### Community 57 - "artifact-socket.ts"
Cohesion: 0.42
Nodes (7): ArtifactSocketOptions, Pending, SentRequest, SocketStatus, Artifact, ArtifactRequest, PacketEntry

### Community 58 - "stream_worker.rs"
Cohesion: 0.28
Nodes (3): run(), generate_worker_id(), run()

### Community 70 - "Docker README"
Cohesion: 0.39
Nodes (6): x-syncflow-base anchor, Docker README, config.dev.toml mount, redis.conf template (ACL, AOF), RedisInsight, APP__ env var config override

### Community 71 - "Launch mode"
Cohesion: 0.25
Nodes (7): Dispatcher launch mode (in-process tokio), ECS launch mode (Fargate, planned), Launch mode, Process launch mode (subprocess room), Session status flow (Queued/Launching/Running/Stopped/Failed), stream-worker subcommand, ECS service app-stream-worker (2 tasks)

### Community 72 - "AppConfig"
Cohesion: 0.39
Nodes (3): AppConfig, S3Config, WebSocketConfig

### Community 74 - "Artifact (inference model datachannel message)"
Cohesion: 0.33
Nodes (4): Artifact (inference model datachannel message), ElastiCache Serverless / cluster-mode Redis, Per-participant artifact ZSET index, sessions:stream Redis Stream

### Community 75 - "Backend Rules"
Cohesion: 0.40
Nodes (3): Backend Rules, AppError via thiserror (src/errors.rs), docs/architecture.excalidraw

### Community 76 - "README.md"
Cohesion: 0.40
Nodes (3): Session (SyncFlow session / LiveKit room), NSF Grant DRL-2112635, SyncFlow (oele-isis-vanderbilt)

### Community 77 - "query_artifacts"
Cohesion: 0.60
Nodes (3): ArtifactRequest, fetch_artifacts(), query_artifacts()

### Community 79 - "StatusBadge.svelte"
Cohesion: 0.40
Nodes (4): color, colorMap, Props, { status }

## Knowledge Gaps
- **260 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `Artifacts`, `Error` (+255 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 450 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Sending and receiving independently` connect `artifacts_ws.py` to `artifact-socket.spec.ts`?**
  _High betweenness centrality (0.344) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _260 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `artifacts_crud.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12043010752688173 - nodes in this community are weakly interconnected._
- **Why does `AppError` connect `AppError` to `transcripts.rs`, `ClientError`, `stream_launcher.rs`, `artifacts_crud.rs`, `dispatcher_launcher.rs`, `launcher/mod.rs`, `RoomLauncher`, `InProcessSessionQueue`, `process_launcher.rs`, `query_artifacts`, `session_listener.rs`, `ws_artifacts.rs`, `crate`, `super`, `LogFormat`, `LaunchResult`, `NewSessionMessage`?**
  _High betweenness centrality (0.236) - this node is a cross-community bridge._
- **Should `RoomRegistry` be split into smaller, more focused modules?**
  _Cohesion score 0.1206896551724138 - nodes in this community are weakly interconnected._
- **Should `ArtifactQueryPanel.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.1168091168091168 - nodes in this community are weakly interconnected._
- **Should `process_launcher.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05143191116306254 - nodes in this community are weakly interconnected._