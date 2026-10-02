<script lang="ts">
	import { Alert, Spinner } from 'flowbite-svelte';
	import type { Artifact } from '#lib/api/types';
	import ArtifactCard from './ArtifactCard.svelte';
	import { newestFirst } from './artifact-utils';

	interface Props {
		artifacts: Artifact[];
		isLoading: boolean;
		error: string | null;
		hasQueried: boolean;
	}

	let { artifacts, isLoading, error, hasQueried }: Props = $props();

	const sorted = $derived(newestFirst(artifacts));
</script>

<!-- Fills the remaining page height and is the only scroller on the page. -->
<div class="flex min-h-64 w-full flex-1 flex-col gap-4 overflow-y-auto">
	{#if isLoading}
		<div class="flex justify-center py-12">
			<Spinner size="12" />
		</div>
	{:else if error}
		<Alert color="red">{error}</Alert>
	{:else if artifacts.length === 0 && hasQueried}
		<Alert color="primary">No artifacts found matching your query.</Alert>
	{:else if artifacts.length > 0}
		{#each sorted as artifact, i (i)}
			<ArtifactCard {artifact} />
		{/each}
	{/if}
</div>
