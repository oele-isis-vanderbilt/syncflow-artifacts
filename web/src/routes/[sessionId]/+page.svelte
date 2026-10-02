<script lang="ts">
	import { Breadcrumb, BreadcrumbItem } from 'flowbite-svelte';
	import type { Artifact, ArtifactRequest } from '#lib/api/types';
	import { queryArtifacts, ApiError } from '#lib/api/client';
	import ArtifactQueryForm from '#lib/features/artifacts/ArtifactQueryForm.svelte';
	import ArtifactList from '#lib/features/artifacts/ArtifactList.svelte';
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
		} catch (e) {
			error = e instanceof ApiError ? e.message : 'Failed to fetch artifacts';
			artifacts = [];
		} finally {
			isLoading = false;
		}
	}
</script>

<svelte:head><title>Session {data.sessionId} - SyncFlow Artifacts</title></svelte:head>

<!-- Fills <main>'s height so only the artifact list scrolls (see +layout.svelte). -->
<div class="mx-auto flex h-full max-w-screen-xl flex-col gap-6 px-4 py-6">
	<Breadcrumb>
		<BreadcrumbItem href="/" home>Sessions</BreadcrumbItem>
		<BreadcrumbItem>{data.sessionId}</BreadcrumbItem>
	</Breadcrumb>

	<SessionDetailsCard sessionId={data.sessionId} details={data.details} />

	<ArtifactQueryForm
		bind:participantId
		bind:startDate
		bind:endDate
		{isLoading}
		onquery={handleQuery}
	/>

	<ArtifactList {artifacts} {isLoading} {error} {hasQueried} />
</div>
