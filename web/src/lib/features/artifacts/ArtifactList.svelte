<script lang="ts">
	import { Alert, Button, Spinner } from 'flowbite-svelte';
	import { DownloadOutline } from 'flowbite-svelte-icons';
	import type { Artifact } from '#lib/api/types';
	import ArtifactCard from './ArtifactCard.svelte';
	import { newestFirst } from './artifact-utils';

	interface Props {
		artifacts: Artifact[];
		isLoading: boolean;
		error: string | null;
		hasQueried: boolean;
		/** Download the current results as JSON; the button is hidden when omitted. */
		ondownload?: () => void;
	}

	let { artifacts, isLoading, error, hasQueried, ondownload }: Props = $props();

	const sorted = $derived(newestFirst(artifacts));
	const showToolbar = $derived(!isLoading && !error && artifacts.length > 0);
</script>

<!-- Fills the remaining page height; only the results below the toolbar scroll. -->
<div class="flex min-h-64 w-full flex-1 flex-col gap-4">
	{#if showToolbar}
		<div class="flex items-center justify-between">
			<p class="text-sm text-gray-600 dark:text-gray-400">
				{artifacts.length}
				{artifacts.length === 1 ? 'artifact' : 'artifacts'}
			</p>
			{#if ondownload}
				<Button color="alternative" size="sm" onclick={ondownload}>
					<DownloadOutline class="me-2 h-4 w-4" />
					Download JSON
				</Button>
			{/if}
		</div>
	{/if}

	<div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto">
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
</div>
