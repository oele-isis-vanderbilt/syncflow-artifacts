<script lang="ts">
	import { Breadcrumb, BreadcrumbItem, Button } from 'flowbite-svelte';
	import { resolve } from '$app/paths';
	import type { Artifact, ArtifactRequest } from '#lib/api/types';
	import { queryArtifacts, ApiError } from '#lib/api/client';
	import ArtifactQueryForm from '#lib/features/artifacts/ArtifactQueryForm.svelte';
	import ArtifactList from '#lib/features/artifacts/ArtifactList.svelte';
	import {
		artifactsFilename,
		downloadJson,
		newestFirst
	} from '#lib/features/artifacts/artifact-utils';
	import SessionDetailsCard from '#lib/features/sessions/SessionDetailsCard.svelte';

	let { data } = $props();

	// Form state
	let participantId = $state('');
	let startDate = $state<Date | null>(null);
	let endDate = $state<Date | null>(null);

	// Query state
	let isLoading = $state(false);
	let error = $state<string | null>(null);
	let artifacts = $state<Artifact[]>([]);
	let hasQueried = $state(false);
	// The request behind `artifacts`, so the export is named after the query that produced it.
	let lastRequest = $state<ArtifactRequest | null>(null);

	async function handleQuery() {
		if (!participantId.trim()) return;

		isLoading = true;
		error = null;
		hasQueried = true;

		try {
			const request: ArtifactRequest = {
				kind: 'transcript',
				session_id: data.sessionId,
				participant_id: participantId.trim(),
				start_ts: startDate ? BigInt(startDate.getTime()) : null,
				end_ts: endDate ? BigInt(endDate.getTime()) : null
			};
			artifacts = await queryArtifacts(request);
			lastRequest = request;
		} catch (e) {
			error = e instanceof ApiError ? e.message : 'Failed to fetch artifacts';
			artifacts = [];
			lastRequest = null;
		} finally {
			isLoading = false;
		}
	}

	function handleDownload() {
		if (!lastRequest) return;
		downloadJson(artifactsFilename(lastRequest), newestFirst(artifacts));
	}
</script>

<svelte:head><title>Session {data.sessionId} - SyncFlow Artifacts</title></svelte:head>

<!-- Fills <main>'s height so only the artifact list scrolls (see +layout.svelte). -->
<div class="mx-auto flex h-full max-w-screen-xl flex-col gap-6 px-4 py-6">
	<div class="flex flex-wrap items-center justify-between gap-4">
		<Breadcrumb>
			<BreadcrumbItem href="/" home>Sessions</BreadcrumbItem>
			<BreadcrumbItem>{data.sessionId}</BreadcrumbItem>
		</Breadcrumb>
		<Button
			color="alternative"
			size="sm"
			href={resolve('/[sessionId]/ws', { sessionId: data.sessionId })}
		>
			WebSocket console
		</Button>
	</div>

	<SessionDetailsCard sessionId={data.sessionId} details={data.details} />

	<ArtifactQueryForm
		bind:participantId
		bind:startDate
		bind:endDate
		{isLoading}
		onquery={handleQuery}
	/>

	<ArtifactList {artifacts} {isLoading} {error} {hasQueried} ondownload={handleDownload} />
</div>
