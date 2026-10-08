# Graph Report - syncflow-artifacts  (2026-10-08)

## Corpus Check
- 120 files · ~43,400 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1044 nodes · 1949 edges · 70 communities (50 shown, 20 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 39 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Application Errors
- App Configuration
- Svelte UI Dependencies
- Artifacts CRUD
- Dispatcher Launcher
- Room Launcher Core
- WebSocket Client (Frontend)
- Redis Connection
- In-Process Dispatcher
- Artifact Query Utilities
- Session Queue
- Process Launcher
- Redis Stream Distribution
- Frontend Dev Tooling
- Orchestrator Polling
- Generated TS Bindings
- WebSocket Console UI
- WebSocket Connection Loop
- Frontend Rules
- Redis Keys & Errors
- Session CRUD
- WebSocket Protocol
- Formatting & Styling Tools
- Artifact Renderers
- Design Check Script
- WebSocket Integration Tests
- Session Details Models
- Frontend API Client
- Launch Mode Selection
- Session Messages & Tokens
- npm Scripts
- ECS Deployment
- SyncFlow API Client
- Room Task Runner
- Launch Mode Concepts
- Artifact Metadata
- API Router & State
- SyncFlow Session Tokens
- Binary Entry Point
- Session Pipeline Concepts
- Backend Rules
- TypeScript Config
- Artifact Storage Concepts
- Artifact Deserialization
- Docker Setup
- ESLint Config
- Session Formatting Utils
- SvelteKit Build Stack
- Session Status
- Transcript Artifact
- Architecture Diagram
- HTTP Artifact Route
- Artifact Serde
- Artifact Kind
- Orchestrator Diagram
- Health Check
- WebSocket Upgrade Handler
- Session Listener
- Prettier Config
- Layout Settings
- App Type Declarations
- Favicon
- Graphify Skill Pointer
- Project Instructions
- Package Root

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
- `Design System Rules` --references--> `flowbite-svelte`  [EXTRACTED]
  .claude/rules/design-system.md → web/package.json
- `RoomLauncher` --calls--> `Room Task`  [EXTRACTED]
  docs/architecture.png → CLAUDE.md
- `Room Task` --references--> `RoomRunner`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --references--> `ArtifactHandler`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --calls--> `LiveKit Room`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png

## Import Cycles
- 1-file cycle: `src/syncflow/session_listener.rs -> src/syncflow/session_listener.rs`
- 2-file cycle: `src/launcher/mod.rs -> src/syncflow/session_listener.rs -> src/launcher/mod.rs`
- 2-file cycle: `src/redis/client.rs -> src/redis/keys.rs -> src/redis/client.rs`

## Hyperedges (group relationships)
- **Design system layers** — web_docs_design_system_design_tokens, ref_flowbite_svelte, web_docs_design_system_ui_wrappers, web_docs_design_system_check_design, web_docs_design_system_design_route [EXTRACTED 1.00]
- **Stream mode session distribution (XADD/XREADGROUP)** — streamlauncher, docs_architecture_sessions_stream, docs_architecture_stream_worker, docs_architecture_session_status_flow [EXTRACTED 1.00]
- **RoomLauncher launch modes** — docs_architecture_roomlauncher, dispatcherlauncher, processlauncher, streamlauncher, docs_architecture_ecs [EXTRACTED 1.00]
- **Artifact ingest-to-query pipeline** — docs_architecture_livekit_room, claude_room_task, docs_architecture_redis, docs_architecture_query_api, docs_architecture_sveltekit_frontend [INFERRED 0.85]
- **Per-role ECS staging deployment from one image** — workflows_ecs_deploy_ecr_image, workflows_ecs_deploy_taskdef_json, workflows_ecs_deploy_app_http_service, workflows_ecs_deploy_app_orchestrator_service, workflows_ecs_deploy_app_stream_worker_service [EXTRACTED 1.00]
- **Launch modes behind RoomLauncher trait** — claude_room_launcher_trait, claude_dispatcher_mode, claude_process_mode, claude_stream_mode, claude_ecs_mode [EXTRACTED 1.00]
- **Session to Artifact ingest pipeline** — claude_rabbitmq_consumer, claude_listener_orchestrator, claude_room_task, claude_topic_subscription, claude_artifact, readme_participant_artifact_index [INFERRED 0.85]

## Communities (70 total, 20 thin omitted)

### Community 0 - "Application Errors"
Cohesion: 0.06
Nodes (20): AppError, Artifacts, Config, InvalidWsMessage, Io, Launch, Logging, Queue (+12 more)

### Community 1 - "App Configuration"
Cohesion: 0.07
Nodes (27): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level() (+19 more)

### Community 2 - "Svelte UI Dependencies"
Cohesion: 0.07
Nodes (24): flowbite-svelte, { id, label, value = $bindable(null), helper }, inputValue, Props, color, describedBy, {
		id,
		label,
		value = $bindable(''),
		type = 'text',
		placeholder,
		required = false,
		disabled = false,
		helper,
		error
	}, Props (+16 more)

### Community 3 - "Artifacts CRUD"
Cohesion: 0.08
Nodes (20): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range(), transcript() (+12 more)

### Community 4 - "Dispatcher Launcher"
Cohesion: 0.07
Nodes (13): DispatcherLauncher, DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, MockRoomRunner, test_dispatcher_processes_sessions(), test_launch_enqueues_session(), LivekitRoomRunner, LivekitRoomRunner<H> (+5 more)

### Community 5 - "Room Launcher Core"
Cohesion: 0.08
Nodes (15): LaunchResult, RoomLauncher, ConsumerExit, CancelledByUser, StreamEnded, launch_failure_is_logged_but_continues(), listener(), malformed_message_is_skipped() (+7 more)

### Community 6 - "WebSocket Client (Frontend)"
Cohesion: 0.14
Nodes (15): ArtifactSocket, ArtifactSocketOptions, artifactSocketUrl(), Pending, SentRequest, SocketLike, SocketStatus, artifact (+7 more)

### Community 7 - "Redis Connection"
Cohesion: 0.12
Nodes (9): RedisConfig, build_redis_url(), create_connection(), DEFAULT_TTL, RedisClient, test_put_json_indexed_and_get_entries_between(), test_put_json_indexed_rejects_cross_slot_keys(), test_redis_client_new() (+1 more)

### Community 8 - "In-Process Dispatcher"
Cohesion: 0.12
Nodes (5): Dispatcher, Dispatcher<Q, R>, RoomGuard, RoomHandle, RoomRegistry

### Community 9 - "Artifact Query Utilities"
Cohesion: 0.12
Nodes (22): queryArtifacts(), artifactsFilename(), downloadJson(), filenameSafe(), formatBound(), newestFirst(), { artifacts, isLoading, error, hasQueried, ondownload }, Props (+14 more)

### Community 10 - "Session Queue"
Cohesion: 0.14
Nodes (8): Claim, ClaimToken, InProcess, InProcessSessionQueue, QueueError, Backend, Closed, SessionQueue

### Community 11 - "Process Launcher"
Cohesion: 0.13
Nodes (7): ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm()

### Community 12 - "Redis Stream Distribution"
Cohesion: 0.20
Nodes (12): StreamConfig, ClaimedSession, create_test_client(), DEFAULT_CONSUMER_GROUP, DEFAULT_STREAM_KEY, SessionStream, StreamDiagnostics, StreamSessionMessage (+4 more)

### Community 13 - "Frontend Dev Tooling"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 14 - "Orchestrator Polling"
Cohesion: 0.14
Nodes (5): jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), SEC

### Community 15 - "Generated TS Bindings"
Cohesion: 0.18
Nodes (10): ArtifactKind, BaseArtifact, SessionDetails, SessionParticipant, SessionRecord, SessionStatus, TranscriptArtifact, WordInfo (+2 more)

### Community 16 - "WebSocket Console UI"
Cohesion: 0.09
Nodes (15): WsConsoleState, burst, burstInput, delayError, delayInput, delayMs, endDate, isOpen (+7 more)

### Community 17 - "WebSocket Connection Loop"
Cohesion: 0.19
Nodes (8): dispatch_loop(), effective_delay(), handle_socket(), QueuedRequest, read_loop(), reply(), run_job(), write_loop()

### Community 18 - "Frontend Rules"
Cohesion: 0.18
Nodes (16): Design System Rules, Frontend Rules, API client (#lib/api/client.ts), API types (#lib/api/types.ts), SvelteKit static SPA (web/build), ui-component Skill, flowbite-svelte-icons, Design System Guide (+8 more)

### Community 19 - "Redis Keys & Errors"
Cohesion: 0.14
Nodes (11): ClientError, CrossSlot, InvalidKeyComponent, Redis, artifact_index_key(), artifact_key(), session_key(), session_keys_share_one_hash_tag() (+3 more)

### Community 20 - "Session CRUD"
Cohesion: 0.19
Nodes (5): crud(), queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud

### Community 21 - "WebSocket Protocol"
Cohesion: 0.20
Nodes (11): delay_is_optional(), ID, invalid_frame_keeps_packet_id_when_readable(), InvalidFrame, packet_id_hint(), parses_request_with_flattened_fields_and_delay(), serializes_tagged_replies(), WsArtifactRequest (+3 more)

### Community 22 - "Formatting & Styling Tools"
Cohesion: 0.12
Nodes (16): flowbite, prettier, prettier-plugin-svelte, prettier-plugin-tailwindcss, svelte-check, @sveltejs/vite-plugin-svelte, tailwindcss, @types/node (+8 more)

### Community 23 - "Artifact Renderers"
Cohesion: 0.12
Nodes (11): svelte, { artifact }, isTranscript, Props, { artifact }, Props, renderers, { artifact } (+3 more)

### Community 25 - "Design Check Script"
Cohesion: 0.13
Nodes (9): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, walk() (+1 more)

### Community 26 - "WebSocket Integration Tests"
Cohesion: 0.22
Nodes (7): CONFIG_FIXTURE, malformed_frames_get_errors_and_connection_stays_open(), next_json(), replies_are_tagged_and_delayed(), request(), start_server(), TRANSCRIPT_FIXTURE

### Community 27 - "Session Details Models"
Cohesion: 0.19
Nodes (5): MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant

### Community 28 - "Frontend API Client"
Cohesion: 0.22
Nodes (8): apiGet(), getSessionDetails(), listSessions(), load(), csr, load(), prerender, prerender

### Community 29 - "Launch Mode Selection"
Cohesion: 0.18
Nodes (7): ECS Launcher (planned), Launcher Select, Stream (sessions:stream), SessionOutcome, Canceled, Ended, Failed

### Community 30 - "Session Messages & Tokens"
Cohesion: 0.22
Nodes (5): NewSyncFlowSession, MockTokenProvider, MockTokenProvider, ClonableNewSessionMessage, NewSessionMessage

### Community 31 - "npm Scripts"
Cohesion: 0.15
Nodes (13): scripts, build, check, check:design, check:watch, dev, format, lint (+5 more)

### Community 32 - "ECS Deployment"
Cohesion: 0.20
Nodes (11): ECS Deploy Workflow (staging), APP__ env var config override, ECS service app-http (server, 2 tasks), ECS service app-orchestrator (1 task), AWS OIDC role assumption, build-and-deploy job, CONFIG_TOML secret injection, docker/Dockerfile (+3 more)

### Community 33 - "SyncFlow API Client"
Cohesion: 0.23
Nodes (9): deregister_device(), DeviceRegistration, get_session_details(), register_device(), SyncFlowError, Api, MissingEnvVar, MissingNotificationBinding (+1 more)

### Community 34 - "Room Task Runner"
Cohesion: 0.24
Nodes (3): run(), generate_worker_id(), run()

### Community 35 - "Launch Mode Concepts"
Cohesion: 0.22
Nodes (8): Dispatcher launch mode (in-process tokio), ECS launch mode (Fargate, planned), Launch mode, Process launch mode (subprocess room), Session status flow (Queued/Launching/Running/Stopped/Failed), stream-worker subcommand, sessions:stream Redis Stream, ECS service app-stream-worker (2 tasks)

### Community 37 - "API Router & State"
Cohesion: 0.27
Nodes (5): AppState, router(), run_server(), get_session_details_syncflow(), list_sessions()

### Community 38 - "SyncFlow Session Tokens"
Cohesion: 0.35
Nodes (5): SyncFlowConfig, ProjectClient, RabbitMqParams, SessionTokenProvider, SyncFlowTokenProvider

### Community 40 - "Session Pipeline Concepts"
Cohesion: 0.22
Nodes (10): Listener Orchestrator, RabbitMQ session consumer, Room Task, Topic subscription, ArtifactHandler, Binary Modes (server, orchestrator, room, stream-worker), LiveKit Room, RoomRunner (+2 more)

### Community 41 - "Backend Rules"
Cohesion: 0.22
Nodes (6): Backend Rules, AppError via thiserror (src/errors.rs), docs/architecture.excalidraw, Session (SyncFlow session / LiveKit room), NSF Grant DRL-2112635, SyncFlow (oele-isis-vanderbilt)

### Community 42 - "TypeScript Config"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 43 - "Artifact Storage Concepts"
Cohesion: 0.25
Nodes (5): Artifact (inference model datachannel message), Query API server, ElastiCache Serverless / cluster-mode Redis, HTTP query API (/api/sessions, /api/artifacts), Per-participant artifact ZSET index

### Community 45 - "Docker Setup"
Cohesion: 0.39
Nodes (7): x-syncflow-base anchor, Docker README, config.dev.toml mount, Multi-stage Dockerfile (rust-builder/web-builder/runtime), LLVM/Clang toolchain for LiveKit WebRTC, redis.conf template (ACL, AOF), RedisInsight

### Community 46 - "ESLint Config"
Cohesion: 0.22
Nodes (7): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, globals, typescript-eslint, gitignorePath

### Community 47 - "Session Formatting Utils"
Cohesion: 0.31
Nodes (5): formatDuration(), formatTimestamp(), isActiveSession(), Props, { sessionId, details }

### Community 48 - "SvelteKit Build Stack"
Cohesion: 0.29
Nodes (5): @sveltejs/adapter-static, @sveltejs/kit, @tailwindcss/vite, vitest, greet()

### Community 49 - "Session Status"
Cohesion: 0.25
Nodes (8): SessionRecord, SessionStatus, Failed, Launched, Launching, Queued, Running, Stopped

### Community 51 - "Architecture Diagram"
Cohesion: 0.33
Nodes (6): Syncflow Artifacts Architecture Diagram, Query API (Axum), Redis, Redis Artifacts, Redis Sessions, SvelteKit Frontend

### Community 52 - "HTTP Artifact Route"
Cohesion: 0.48
Nodes (3): ArtifactRequest, fetch_artifacts(), query_artifacts()

### Community 54 - "Artifact Kind"
Cohesion: 0.33
Nodes (3): ArtifactKind, Transcript, BaseArtifact

### Community 55 - "Orchestrator Diagram"
Cohesion: 0.60
Nodes (5): Orchestrator, RabbitMQ (Sessions), Session Listener, SyncFlow API, Token Provider

## Ambiguous Edges - Review These
- `ECS launch mode (Fargate, planned)` → `README.md`  [AMBIGUOUS]
  README.md · relation: references

## Knowledge Gaps
- **230 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `Artifacts`, `Error` (+225 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 395 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **What is the exact relationship between `ECS launch mode (Fargate, planned)` and `README.md`?**
  _Edge tagged AMBIGUOUS (relation: references) - confidence is low._
- **Why does `Room Task` connect `Session Pipeline Concepts` to `Backend Rules`, `Artifact Storage Concepts`, `Launch Mode Selection`, `Architecture Diagram`?**
  _High betweenness centrality (0.428) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _230 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Application Errors` be split into smaller, more focused modules?**
  _Cohesion score 0.061495457721872815 - nodes in this community are weakly interconnected._
- **Why does `RoomLauncher` connect `Launch Mode Selection` to `Session Pipeline Concepts`, `Orchestrator Diagram`?**
  _High betweenness centrality (0.426) - this node is a cross-community bridge._
- **Should `App Configuration` be split into smaller, more focused modules?**
  _Cohesion score 0.06767676767676768 - nodes in this community are weakly interconnected._
- **Why does `AppError` connect `Application Errors` to `App Configuration`, `SyncFlow API Client`, `Artifacts CRUD`, `Dispatcher Launcher`, `API Router & State`, `Room Launcher Core`, `Binary Entry Point`, `Session Queue`, `Process Launcher`, `Orchestrator Polling`, `Redis Keys & Errors`, `HTTP Artifact Route`, `WebSocket Protocol`, `Error Status Mapping`, `Launch Mode Selection`?**
  _High betweenness centrality (0.401) - this node is a cross-community bridge._