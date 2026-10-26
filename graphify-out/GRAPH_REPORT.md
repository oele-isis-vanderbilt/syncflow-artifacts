# Graph Report - syncflow-artifacts  (2026-10-26)

## Corpus Check
- 148 files · ~61,051 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: (none) 6, .example 1, .conf 1)

## Summary
- 1446 nodes · 2805 edges · 89 communities (64 shown, 25 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 52 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e6e59ebc`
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
- session_listener.rs
- types.ts
- WsConsole.svelte
- ws/mod.rs
- flowbite-svelte
- monitor_ws.rs
- crate
- protocol.rs
- package.json
- ArtifactCard.svelte
- SessionCrud
- check-design.mjs
- keys.rs
- common/models.rs
- artifact-socket.ts
- MonitorHub
- LaunchResult
- scripts
- transcripts.rs
- ClientError
- TranscriptArtifact
- Docker README
- HasArtifactMeta
- Artifact
- main.rs
- SessionStatus
- Room Task
- Design System Guide
- compilerOptions
- event.rs
- ArtifactKind
- timeline.ts
- eslint.config.js
- AppState
- room_runner.rs
- Querying it
- Orchestrator
- AppError
- dispatcher_launcher.rs
- monitor.rs
- BaseArtifact
- monitor-socket.spec.ts
- WsConsoleState
- ws_artifacts.rs
- MonitorState
- prettier.config.js
- +layout.ts
- app.d.ts
- Svelte Logo Favicon
- .claude/CLAUDE.md (graphify skill pointer)
- CLAUDE.md project instructions
- syncflow-artifacts
- super
- SessionsTable.svelte
- TestDataCard.svelte
- Backend Rules
- FormField.svelte
- README.md
- ArtifactQueryForm.svelte
- MonitorInspector.svelte
- MonitorPanel.svelte
- Redis
- StatusBadge.svelte
- greet.spec.ts
- FallbackRenderer.svelte
- ref_types
- common
- RoomLauncher
- SessionOutcome

## God Nodes (most connected - your core abstractions)
1. `ClientError` - 64 edges
2. `AppError` - 58 edges
3. `flowbite-svelte` - 30 edges
4. `RedisClient` - 23 edges
5. `AppState` - 22 edges
6. `SyncFlowError` - 21 edges
7. `NewSessionMessage` - 21 edges
8. `SessionCrud` - 20 edges
9. `MonitorHub` - 20 edges
10. `Artifact` - 17 edges

## Surprising Connections (you probably didn't know these)
- `Design System Rules` --references--> `flowbite-svelte`  [EXTRACTED]
  .claude/rules/design-system.md → web/package.json
- `ECS service app-stream-worker (2 tasks)` --semantically_similar_to--> `ECS launch mode (Fargate, planned)`  [INFERRED] [semantically similar]
  .github/workflows/ecs-deploy.yaml → CLAUDE.md
- `Room Task` --references--> `ArtifactHandler`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --calls--> `LiveKit Room`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --shares_data_with--> `Redis`  [EXTRACTED]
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

## Communities (89 total, 25 thin omitted)

### Community 0 - "stream_launcher.rs"
Cohesion: 0.17
Nodes (6): create_test_client(), StreamLauncher, test_launch_publishes_to_stream(), test_launch_records_queued_status(), test_launch_skips_duplicate_active_session(), test_stream_config()

### Community 1 - "common/config.rs"
Cohesion: 0.07
Nodes (31): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level() (+23 more)

### Community 2 - "stream.rs"
Cohesion: 0.20
Nodes (12): StreamConfig, ClaimedSession, create_test_client(), DEFAULT_CONSUMER_GROUP, DEFAULT_STREAM_KEY, SessionStream, StreamDiagnostics, StreamSessionMessage (+4 more)

### Community 3 - "artifacts_crud.rs"
Cohesion: 0.08
Nodes (21): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), falls_back_to_timestamp_utc_when_track_start_missing(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range() (+13 more)

### Community 4 - "SyncFlowError"
Cohesion: 0.13
Nodes (12): NewSyncFlowSession, MockTokenProvider, MockTokenProvider, SyncFlowError, Api, MissingEnvVar, MissingNotificationBinding, MissingServerUrl (+4 more)

### Community 5 - "launcher/mod.rs"
Cohesion: 0.24
Nodes (3): ECS Launcher (planned), Launcher Select, Stream (sessions:stream)

### Community 6 - "artifact-socket.spec.ts"
Cohesion: 0.18
Nodes (7): ArtifactSocket, artifactSocketUrl(), artifact, FakeSocket, request, setup(), ApiError

### Community 7 - "redis/client.rs"
Cohesion: 0.14
Nodes (13): RedisConfig, build_redis_url(), create_connection(), DEFAULT_TTL, KeyTtl, Default, Persist, Seconds (+5 more)

### Community 8 - "RoomRegistry"
Cohesion: 0.12
Nodes (5): Dispatcher, Dispatcher<Q, R>, RoomGuard, RoomHandle, RoomRegistry

### Community 9 - "ArtifactQueryPanel.svelte"
Cohesion: 0.12
Nodes (22): queryArtifacts(), artifactsFilename(), downloadJson(), filenameSafe(), formatBound(), newestFirst(), { artifacts, isLoading, error, hasQueried, ondownload }, Props (+14 more)

### Community 10 - "InProcessSessionQueue"
Cohesion: 0.14
Nodes (8): Claim, ClaimToken, InProcess, InProcessSessionQueue, QueueError, Backend, Closed, SessionQueue

### Community 11 - "process_launcher.rs"
Cohesion: 0.13
Nodes (7): ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm()

### Community 12 - "artifacts_ws.py"
Cohesion: 0.05
Nodes (20): ArtifactsListener, main(), on_recv_message(), send_queries(), QuerySender, ws_url(), Closing the connection, Error reply (+12 more)

### Community 13 - "Frontend Dev Tooling"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 14 - "session_listener.rs"
Cohesion: 0.05
Nodes (27): SyncFlowConfig, jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), SEC, deregister_device(), DeviceRegistration (+19 more)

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
Cohesion: 0.16
Nodes (7): flowbite-svelte, { children }, { data }, hasNoSessions, { data }, { data }, { data }

### Community 19 - "monitor_ws.rs"
Cohesion: 0.17
Nodes (15): assert_quiet(), clients_of_one_session_share_a_follower_per_replica(), CONFIG_FIXTURE, follower_stops_after_last_client_leaves(), invalid_session_id_is_rejected(), late_client_only_gets_queries_after_it_connects(), mirror_returns_exactly_the_artifacts_the_client_received(), mirrors_http_and_ws_queries_from_every_replica() (+7 more)

### Community 20 - "crate"
Cohesion: 0.16
Nodes (8): ArtifactRequest, fetch_artifacts(), query_artifacts(), get_latest_session(), get_session_details_syncflow(), LATEST_SESSION_CACHE_CONTROL, list_sessions(), Json

### Community 21 - "protocol.rs"
Cohesion: 0.10
Nodes (16): MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant, delay_is_optional(), ID, invalid_frame_keeps_packet_id_when_readable() (+8 more)

### Community 22 - "package.json"
Cohesion: 0.10
Nodes (19): flowbite, prettier, prettier-plugin-svelte, prettier-plugin-tailwindcss, svelte-check, @sveltejs/adapter-static, @sveltejs/kit, @sveltejs/vite-plugin-svelte (+11 more)

### Community 23 - "ArtifactCard.svelte"
Cohesion: 0.22
Nodes (7): { artifact }, isTranscript, Props, { artifact }, confidencePercent, formattedTime, Props

### Community 24 - "SessionCrud"
Cohesion: 0.18
Nodes (7): crud(), latest_active_session_is_newest_with_a_record(), LATEST_SESSION_CANDIDATES, queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud

### Community 25 - "check-design.mjs"
Cohesion: 0.13
Nodes (9): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, walk() (+1 more)

### Community 26 - "keys.rs"
Cohesion: 0.19
Nodes (8): api_events_key(), artifact_index_key(), artifact_key(), session_key(), session_keys_share_one_hash_tag(), session_tag(), SESSIONS_ACTIVE_KEY, SESSIONS_ALL_KEY

### Community 28 - "artifact-socket.ts"
Cohesion: 0.21
Nodes (13): ArtifactSocketOptions, Pending, SentRequest, Artifact, ArtifactRequest, apiGet(), getSessionDetails(), listSessions() (+5 more)

### Community 29 - "MonitorHub"
Cohesion: 0.06
Nodes (20): MonitorConfig, MAX_BACKOFF, MIN_BACKOFF, parse_event(), READ_COUNT, READ_TIMEOUT_MARGIN, rebuild(), run() (+12 more)

### Community 30 - "LaunchResult"
Cohesion: 0.15
Nodes (3): LaunchResult, TrackedLauncher, TrackedLauncher<L>

### Community 31 - "scripts"
Cohesion: 0.15
Nodes (13): scripts, build, check, check:design, check:watch, dev, format, lint (+5 more)

### Community 32 - "transcripts.rs"
Cohesion: 0.10
Nodes (29): args(), ARTIFACTS_PER_PARTICIPANT, DEFAULT_RNG_SEED, DEFAULT_SESSION_ID, DEFAULT_START, defaults_match_test_session(), parse_args(), parse_start() (+21 more)

### Community 33 - "ClientError"
Cohesion: 0.15
Nodes (5): ClientError, CrossSlot, InvalidKeyComponent, Redis, RedisClient

### Community 35 - "Docker README"
Cohesion: 0.07
Nodes (33): Artifact (inference model datachannel message), Dispatcher launch mode (in-process tokio), ECS launch mode (Fargate, planned), Launch mode, Listener Orchestrator, Process launch mode (subprocess room), Query API server, RabbitMQ session consumer (+25 more)

### Community 38 - "main.rs"
Cohesion: 0.11
Nodes (8): await_shutdown(), main(), run(), generate_worker_id(), run(), CONFIG_FIXTURE, latest_returns_newest_active_session_with_poll_hint(), session_record()

### Community 39 - "SessionStatus"
Cohesion: 0.25
Nodes (8): SessionRecord, SessionStatus, Failed, Launched, Launching, Queued, Running, Stopped

### Community 40 - "Room Task"
Cohesion: 0.29
Nodes (8): Room Task, Topic subscription, ArtifactHandler, Binary Modes (server, orchestrator, room, stream-worker), LiveKit Room, RoomRunner, Session Status Flow (Queued→Launching→Running→Stopped), Stream Worker (N instances)

### Community 41 - "Design System Guide"
Cohesion: 0.18
Nodes (16): Design System Rules, Frontend Rules, API client (#lib/api/client.ts), API types (#lib/api/types.ts), SvelteKit static SPA (web/build), ui-component Skill, flowbite-svelte-icons, Design System Guide (+8 more)

### Community 42 - "compilerOptions"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 43 - "event.rs"
Cohesion: 0.15
Nodes (11): ApiEvent, event(), event_round_trips_through_json(), messages_are_tagged_by_type(), MonitorMessage, Event, Lagged, RequestOrigin (+3 more)

### Community 45 - "timeline.ts"
Cohesion: 0.23
Nodes (16): clientKey(), clientLabel(), countClients(), Dot, LaggedMarker, Lane, layout(), MarkerPosition (+8 more)

### Community 46 - "eslint.config.js"
Cohesion: 0.22
Nodes (7): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, globals, typescript-eslint, gitignorePath

### Community 47 - "AppState"
Cohesion: 0.17
Nodes (5): AppState, router(), run_server(), ClientIp, ws_handler()

### Community 48 - "room_runner.rs"
Cohesion: 0.14
Nodes (6): LivekitRoomRunner, LivekitRoomRunner<H>, RoomOutcome, Canceled, Ended, Failed

### Community 49 - "Querying it"
Cohesion: 0.18
Nodes (11): HTTP, Locally, or from inside the VPC, Querying it, Request format, Running it, Staging (on orchestrator start), Test data, Watching queries live (+3 more)

### Community 50 - "Orchestrator"
Cohesion: 0.60
Nodes (5): Orchestrator, RabbitMQ (Sessions), Session Listener, SyncFlow API, Token Provider

### Community 51 - "AppError"
Cohesion: 0.11
Nodes (15): AppError, Artifacts, Config, InvalidWsMessage, Io, Launch, Logging, MonitorDisabled (+7 more)

### Community 52 - "dispatcher_launcher.rs"
Cohesion: 0.12
Nodes (7): DispatcherLauncher, DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, MockRoomRunner, test_dispatcher_processes_sessions(), test_launch_enqueues_session(), RoomRunner

### Community 53 - "monitor.rs"
Cohesion: 0.20
Nodes (5): lagged_frame(), lagged_frame_reports_missed_count(), mirror(), monitor_ws_handler(), MonitorQuery

### Community 55 - "monitor-socket.spec.ts"
Cohesion: 0.20
Nodes (9): SocketLike, SocketStatus, MonitorMessage, MonitorSocket, MonitorSocketOptions, monitorSocketUrl(), parseMonitorFrame(), FakeSocket (+1 more)

### Community 57 - "ws_artifacts.rs"
Cohesion: 0.20
Nodes (12): CONFIG_FIXTURE, idle_connection_is_pinged(), malformed_frames_get_errors_and_connection_stays_open(), next_json(), participant_identity_is_returned_and_lookup_stays_on_id(), replies_are_tagged_and_delayed(), request(), start_server() (+4 more)

### Community 70 - "super"
Cohesion: 0.20
Nodes (6): health(), health_returns_ok(), disabled_timer_never_fires(), first_tick_waits_a_full_interval(), ping(), PingTimer

### Community 71 - "SessionsTable.svelte"
Cohesion: 0.20
Nodes (8): vitest, formatDuration(), formatTimestamp(), isActiveSession(), Props, { sessionId, details }, Props, { sessions }

### Community 73 - "TestDataCard.svelte"
Cohesion: 0.29
Nodes (7): TEST_PARTICIPANTS, TEST_SESSION_ID, TEST_SESSION_START, { participantId = $bindable() }, Props, participantId, participantId

### Community 74 - "Backend Rules"
Cohesion: 0.40
Nodes (3): Backend Rules, AppError via thiserror (src/errors.rs), docs/architecture.excalidraw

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

### Community 78 - "MonitorInspector.svelte"
Cohesion: 0.15
Nodes (11): event, json, Props, { selected }, { layout, selectedId, onselect, onstep }, Props, dotLabel(), formatClock() (+3 more)

### Community 79 - "MonitorPanel.svelte"
Cohesion: 0.22
Nodes (8): isOpen, monitor, Props, { sessionId }, sliderValue, statusColor, zoomLabel, ZOOM_LEVELS

### Community 80 - "Redis"
Cohesion: 0.33
Nodes (6): Syncflow Artifacts Architecture Diagram, Query API (Axum), Redis, Redis Artifacts, Redis Sessions, SvelteKit Frontend

### Community 81 - "StatusBadge.svelte"
Cohesion: 0.40
Nodes (4): color, colorMap, Props, { status }

### Community 83 - "FallbackRenderer.svelte"
Cohesion: 0.29
Nodes (4): svelte, { artifact }, Props, renderers

### Community 88 - "SessionOutcome"
Cohesion: 0.50
Nodes (4): SessionOutcome, Canceled, Ended, Failed

## Knowledge Gaps
- **296 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `LATEST_SESSION_CACHE_CONTROL`, `Artifacts` (+291 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 540 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Sending and receiving independently` connect `artifacts_ws.py` to `artifact-socket.spec.ts`?**
  _High betweenness centrality (0.331) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _296 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `common/config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06648936170212766 - nodes in this community are weakly interconnected._
- **Why does `ArtifactRequest` connect `artifact-socket.ts` to `artifact-socket.spec.ts`, `ArtifactQueryPanel.svelte`, `types.ts`, `WsConsole.svelte`, `WsConsoleState`?**
  _High betweenness centrality (0.184) - this node is a cross-community bridge._
- **Should `artifacts_crud.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08115942028985507 - nodes in this community are weakly interconnected._
- **Should `SyncFlowError` be split into smaller, more focused modules?**
  _Cohesion score 0.13230769230769232 - nodes in this community are weakly interconnected._
- **Should `redis/client.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1422924901185771 - nodes in this community are weakly interconnected._