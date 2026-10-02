<script lang="ts">
	import { Alert, Spinner } from 'flowbite-svelte';
	import type { Artifact } from '#lib/api/types';
	import ArtifactCard from './ArtifactCard.svelte';

	interface Props {
		artifacts: Artifact[];
		isLoading: boolean;
		error: string | null;
		hasQueried: boolean;
	}

	let { artifacts, isLoading, error, hasQueried }: Props = $props();
</script>

{#if isLoading}
	<div class="flex justify-center py-12">
		<Spinner size="12" />
	</div>
{:else if error}
	<Alert color="red">{error}</Alert>
{:else if artifacts.length === 0 && hasQueried}
	<Alert color="primary">No artifacts found matching your query.</Alert>
{:else if artifacts.length > 0}
	<div class="flex flex-col gap-4">
		{#each artifacts as artifact, i (i)}
			<ArtifactCard {artifact} />
		{/each}
	</div>
{/if}
