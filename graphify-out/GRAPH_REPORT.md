# Graph Report - syncflow-artifacts  (2026-10-08)

## Corpus Check
- 114 files · ~45,852 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: (none) 6, .example 1, .conf 1)

## Summary
- 1090 nodes · 2007 edges · 71 communities (52 shown, 19 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 47 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `8679bfaa`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- AppError
- common/config.rs
- flowbite-svelte
- artifacts_crud.rs
- room_runner.rs
- .run_once
- artifact-socket.spec.ts
- ClientError
- RoomRegistry
- ArtifactList.svelte
- InProcessSessionQueue
- process_launcher.rs
- artifacts_ws.py
- Frontend Dev Tooling
- SyncFlowError
- types.ts
- WsConsole.svelte
- ws/mod.rs
- flowbite-svelte
- DispatcherLauncher<R, T>
- tests/config.rs
- protocol.rs
- package.json
- ArtifactCard.svelte
- [sessionId]/+page.svelte
- check-design.mjs
- ws_artifacts.rs
- FormField.svelte
- client.ts
- launcher/mod.rs
- NewSessionMessage
- scripts
- Query API server
- ArtifactQueryForm.svelte
- stream_worker.rs
- Prepare ECS task definitions (per-role jq templating)
- common/models.rs
- AppState
- artifact-socket.ts
- ApiError
- Room Task
- Backend Rules
- compilerOptions
- Artifact (inference model datachannel message)
- dispatcher_launcher.rs
- Docker README
- eslint.config.js
- SessionsTable.svelte
- vitest
- SessionQueue
- FallbackRenderer.svelte
- MockLauncher
- crate
- RoomLauncher
- WsConsoleState
- Orchestrator
- super
- StatusBadge.svelte
- session_listener.rs
- prettier.config.js
- +layout.ts
- app.d.ts
- Svelte Logo Favicon
- .claude/CLAUDE.md (graphify skill pointer)
- CLAUDE.md project instructions
- syncflow-artifacts

## God Nodes (most connected - your core abstractions)
1. `ClientError` - 52 edges
2. `AppError` - 51 edges
3. `flowbite-svelte` - 22 edges
4. `SyncFlowError` - 21 edges
5. `NewSessionMessage` - 21 edges
6. `SessionCrud` - 19 edges
7. `Artifact` - 16 edges
8. `AppState` - 15 edges
9. `TranscriptArtifact` - 15 edges
10. `InProcessSessionQueue` - 15 edges

## Surprising Connections (you probably didn't know these)
- `RoomLauncher` --calls--> `Room Task`  [EXTRACTED]
  docs/architecture.png → CLAUDE.md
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

## Communities (71 total, 19 thin omitted)

### Community 0 - "AppError"
Cohesion: 0.07
Nodes (19): init(), AppError, Artifacts, Config, InvalidWsMessage, Io, Launch, Logging (+11 more)

### Community 1 - "common/config.rs"
Cohesion: 0.07
Nodes (26): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level() (+18 more)

### Community 2 - "flowbite-svelte"
Cohesion: 0.18
Nodes (4): { children }, { data }, hasNoSessions, { data }

### Community 3 - "artifacts_crud.rs"
Cohesion: 0.13
Nodes (11): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range(), transcript() (+3 more)

### Community 4 - "room_runner.rs"
Cohesion: 0.13
Nodes (8): MockRoomRunner, LivekitRoomRunner, LivekitRoomRunner<H>, RoomOutcome, Canceled, Ended, Failed, RoomRunner

### Community 5 - ".run_once"
Cohesion: 0.20
Nodes (8): ConsumerExit, CancelledByUser, StreamEnded, SyncFlowSessionListener<L>, SyncFlowSessionListenerError, AMQP, Io, QueueNotDeclared

### Community 6 - "artifact-socket.spec.ts"
Cohesion: 0.24
Nodes (5): SocketLike, artifact, FakeSocket, request, setup()

### Community 7 - "ClientError"
Cohesion: 0.05
Nodes (37): RedisConfig, StreamConfig, crud(), queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud, build_redis_url() (+29 more)

### Community 8 - "RoomRegistry"
Cohesion: 0.12
Nodes (5): Dispatcher, Dispatcher<Q, R>, RoomGuard, RoomHandle, RoomRegistry

### Community 9 - "ArtifactList.svelte"
Cohesion: 0.22
Nodes (11): artifactsFilename(), downloadJson(), filenameSafe(), formatBound(), newestFirst(), { artifacts, isLoading, error, hasQueried, ondownload }, Props, showToolbar (+3 more)

### Community 10 - "InProcessSessionQueue"
Cohesion: 0.15
Nodes (8): Claim, ClaimToken, InProcess, NewSyncFlowSession, InProcessSessionQueue, QueueError, Backend, Closed

### Community 11 - "process_launcher.rs"
Cohesion: 0.12
Nodes (8): MockTokenProvider, ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm()

### Community 12 - "artifacts_ws.py"
Cohesion: 0.06
Nodes (18): ArtifactsListener, main(), on_recv_message(), send_queries(), QuerySender, ws_url(), Error reply, Following a live session (+10 more)

### Community 13 - "Frontend Dev Tooling"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 14 - "SyncFlowError"
Cohesion: 0.05
Nodes (19): SyncFlowConfig, jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), SEC, deregister_device(), DeviceRegistration (+11 more)

### Community 15 - "types.ts"
Cohesion: 0.18
Nodes (10): ArtifactKind, BaseArtifact, SessionDetails, SessionParticipant, SessionRecord, SessionStatus, TranscriptArtifact, WordInfo (+2 more)

### Community 16 - "WsConsole.svelte"
Cohesion: 0.12
Nodes (14): burst, burstInput, delayError, delayInput, delayMs, endDate, isOpen, participantId (+6 more)

### Community 17 - "ws/mod.rs"
Cohesion: 0.15
Nodes (9): dispatch_loop(), effective_delay(), handle_socket(), QueuedRequest, read_loop(), reply(), run_job(), write_loop() (+1 more)

### Community 18 - "flowbite-svelte"
Cohesion: 0.18
Nodes (17): Design System Rules, Frontend Rules, API client (#lib/api/client.ts), API types (#lib/api/types.ts), SvelteKit static SPA (web/build), ui-component Skill, flowbite-svelte, flowbite-svelte-icons (+9 more)

### Community 19 - "DispatcherLauncher<R, T>"
Cohesion: 0.20
Nodes (4): DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, test_dispatcher_processes_sessions(), test_launch_enqueues_session()

### Community 20 - "tests/config.rs"
Cohesion: 0.21
Nodes (9): defaults_apply_without_optional_sections(), device_comments_default_and_override(), logging_section_is_read(), parse(), partial_logging_section_uses_defaults(), participant_identity_default_and_override(), ROOT, TABLES (+1 more)

### Community 21 - "protocol.rs"
Cohesion: 0.10
Nodes (16): MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant, delay_is_optional(), ID, invalid_frame_keeps_packet_id_when_readable() (+8 more)

### Community 22 - "package.json"
Cohesion: 0.12
Nodes (16): flowbite, prettier, prettier-plugin-svelte, prettier-plugin-tailwindcss, svelte-check, @sveltejs/vite-plugin-svelte, tailwindcss, @types/node (+8 more)

### Community 23 - "ArtifactCard.svelte"
Cohesion: 0.22
Nodes (7): { artifact }, isTranscript, Props, { artifact }, confidencePercent, formattedTime, Props

### Community 24 - "[sessionId]/+page.svelte"
Cohesion: 0.18
Nodes (11): queryArtifacts(), artifacts, { data }, endDate, error, handleQuery(), hasQueried, isLoading (+3 more)

### Community 25 - "check-design.mjs"
Cohesion: 0.13
Nodes (9): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, walk() (+1 more)

### Community 26 - "ws_artifacts.rs"
Cohesion: 0.20
Nodes (7): CONFIG_FIXTURE, malformed_frames_get_errors_and_connection_stays_open(), next_json(), replies_are_tagged_and_delayed(), request(), start_server(), TRANSCRIPT_FIXTURE

### Community 27 - "FormField.svelte"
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

### Community 28 - "client.ts"
Cohesion: 0.22
Nodes (8): apiGet(), getSessionDetails(), listSessions(), load(), csr, load(), prerender, prerender

### Community 29 - "launcher/mod.rs"
Cohesion: 0.18
Nodes (6): ECS Launcher (planned), LaunchResult, SessionOutcome, Canceled, Ended, Failed

### Community 30 - "NewSessionMessage"
Cohesion: 0.18
Nodes (4): TrackedLauncher, TrackedLauncher<L>, ClonableNewSessionMessage, NewSessionMessage

### Community 31 - "scripts"
Cohesion: 0.15
Nodes (13): scripts, build, check, check:design, check:watch, dev, format, lint (+5 more)

### Community 32 - "Query API server"
Cohesion: 0.25
Nodes (5): Query API server, APP__ env var config override, HTTP query API (/api/sessions, /api/artifacts), ECS service app-http (server, 2 tasks), CONFIG_TOML secret injection

### Community 33 - "ArtifactQueryForm.svelte"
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

### Community 34 - "stream_worker.rs"
Cohesion: 0.28
Nodes (3): run(), generate_worker_id(), run()

### Community 35 - "Prepare ECS task definitions (per-role jq templating)"
Cohesion: 0.12
Nodes (18): Dispatcher launch mode (in-process tokio), ECS launch mode (Fargate, planned), Launch mode, Listener Orchestrator, Process launch mode (subprocess room), RabbitMQ session consumer, Session status flow (Queued/Launching/Running/Stopped/Failed), stream-worker subcommand (+10 more)

### Community 36 - "common/models.rs"
Cohesion: 0.05
Nodes (18): Artifact, Transcript, ArtifactKind, Transcript, BaseArtifact, HasArtifactMeta, SessionRecord, SessionStatus (+10 more)

### Community 37 - "AppState"
Cohesion: 0.26
Nodes (5): AppState, router(), run_server(), await_shutdown(), main()

### Community 38 - "artifact-socket.ts"
Cohesion: 0.36
Nodes (8): ArtifactSocketOptions, artifactSocketUrl(), Pending, SentRequest, SocketStatus, Artifact, ArtifactRequest, PacketEntry

### Community 40 - "Room Task"
Cohesion: 0.16
Nodes (15): Room Task, Topic subscription, ArtifactHandler, Binary Modes (server, orchestrator, room, stream-worker), Syncflow Artifacts Architecture Diagram, LiveKit Room, Query API (Axum), Redis (+7 more)

### Community 41 - "Backend Rules"
Cohesion: 0.20
Nodes (6): Backend Rules, AppError via thiserror (src/errors.rs), docs/architecture.excalidraw, Session (SyncFlow session / LiveKit room), NSF Grant DRL-2112635, SyncFlow (oele-isis-vanderbilt)

### Community 42 - "compilerOptions"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 43 - "Artifact (inference model datachannel message)"
Cohesion: 0.40
Nodes (3): Artifact (inference model datachannel message), ElastiCache Serverless / cluster-mode Redis, Per-participant artifact ZSET index

### Community 45 - "Docker README"
Cohesion: 0.39
Nodes (7): x-syncflow-base anchor, Docker README, config.dev.toml mount, Multi-stage Dockerfile (rust-builder/web-builder/runtime), LLVM/Clang toolchain for LiveKit WebRTC, redis.conf template (ACL, AOF), RedisInsight

### Community 46 - "eslint.config.js"
Cohesion: 0.22
Nodes (7): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, globals, typescript-eslint, gitignorePath

### Community 47 - "SessionsTable.svelte"
Cohesion: 0.22
Nodes (7): formatDuration(), formatTimestamp(), isActiveSession(), Props, { sessionId, details }, Props, { sessions }

### Community 48 - "vitest"
Cohesion: 0.29
Nodes (5): @sveltejs/adapter-static, @sveltejs/kit, @tailwindcss/vite, vitest, greet()

### Community 50 - "FallbackRenderer.svelte"
Cohesion: 0.29
Nodes (4): svelte, { artifact }, Props, renderers

### Community 52 - "crate"
Cohesion: 0.21
Nodes (5): ArtifactRequest, fetch_artifacts(), query_artifacts(), get_session_details_syncflow(), list_sessions()

### Community 55 - "Orchestrator"
Cohesion: 0.47
Nodes (6): Launcher Select, Orchestrator, RabbitMQ (Sessions), Session Listener, SyncFlow API, Token Provider

### Community 57 - "StatusBadge.svelte"
Cohesion: 0.40
Nodes (4): color, colorMap, Props, { status }

### Community 58 - "session_listener.rs"
Cohesion: 0.21
Nodes (6): SessionNotificationBinding, launch_failure_is_logged_but_continues(), listener(), malformed_message_is_skipped(), session_message_is_launched(), SyncFlowSessionListener

## Knowledge Gaps
- **237 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `Artifacts`, `Error` (+232 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 420 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Sending and receiving independently` connect `artifacts_ws.py` to `ApiError`?**
  _High betweenness centrality (0.339) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _237 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `AppError` be split into smaller, more focused modules?**
  _Cohesion score 0.06775510204081632 - nodes in this community are weakly interconnected._
- **Why does `AppError` connect `AppError` to `artifacts_crud.rs`, `AppState`, `ClientError`, `InProcessSessionQueue`, `process_launcher.rs`, `dispatcher_launcher.rs`, `SyncFlowError`, `DispatcherLauncher<R, T>`, `crate`, `protocol.rs`, `RoomLauncher`, `session_listener.rs`, `launcher/mod.rs`, `NewSessionMessage`?**
  _High betweenness centrality (0.276) - this node is a cross-community bridge._
- **Should `common/config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0743321718931475 - nodes in this community are weakly interconnected._
- **Should `artifacts_crud.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12962962962962962 - nodes in this community are weakly interconnected._
- **Should `room_runner.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13450292397660818 - nodes in this community are weakly interconnected._