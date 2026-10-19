<script lang="ts">
	import type { Artifact, ArtifactRequest } from '#lib/api/types';
	import { queryArtifacts, ApiError } from '#lib/api/client';
	import ArtifactQueryForm from './ArtifactQueryForm.svelte';
	import ArtifactList from './ArtifactList.svelte';
	import { artifactsFilename, downloadJson, newestFirst } from './artifact-utils';

	interface Props {
		sessionId: string;
		/** Bindable, so a page can pick the participant (e.g. from a list of known IDs). */
		participantId?: string;
	}

	let { sessionId, participantId = $bindable('') }: Props = $props();

	let startDate = $state<Date | null>(null);
	let endDate = $state<Date | null>(null);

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
				session_id: sessionId,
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

<ArtifactQueryForm
	bind:participantId
	bind:startDate
	bind:endDate
	{isLoading}
	onquery={handleQuery}
/>

<ArtifactList {artifacts} {isLoading} {error} {hasQueried} ondownload={handleDownload} />
