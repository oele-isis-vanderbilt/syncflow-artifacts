<script lang="ts">
	import { Heading, P, Breadcrumb, BreadcrumbItem } from 'flowbite-svelte';
	import type { Artifact, ArtifactRequest } from '#lib/api/types';
	import { queryArtifacts, ApiError } from '#lib/api/client';
	import ArtifactQueryForm from '#lib/features/artifacts/ArtifactQueryForm.svelte';
	import ArtifactList from '#lib/features/artifacts/ArtifactList.svelte';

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

<div class="mx-auto flex max-w-screen-xl flex-col gap-6 px-4 py-12">
	<Breadcrumb>
		<BreadcrumbItem href="/" home>Sessions</BreadcrumbItem>
		<BreadcrumbItem>{data.sessionId}</BreadcrumbItem>
	</Breadcrumb>

	<div>
		<Heading tag="h2" class="text-2xl md:text-3xl">Session: {data.sessionId}</Heading>
		<P class="mt-2 text-gray-500 dark:text-gray-400">
			Query artifacts by participant and time range.
		</P>
	</div>

	<ArtifactQueryForm
		bind:participantId
		bind:startDate
		bind:endDate
		{isLoading}
		onquery={handleQuery}
	/>

	<ArtifactList {artifacts} {isLoading} {error} {hasQueried} />
</div>
