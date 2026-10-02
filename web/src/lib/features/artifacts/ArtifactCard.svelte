<script lang="ts">
	import { Card } from 'flowbite-svelte';
	import type { Artifact, TranscriptArtifact } from '#lib/api/types';
	import TranscriptRenderer from './renderers/TranscriptRenderer.svelte';

	interface Props {
		artifact: Artifact;
	}

	let { artifact }: Props = $props();

	// Type guard for transcript artifacts
	const isTranscript = $derived(artifact.kind === 'transcript');
</script>

<Card size="xl" class="p-4 sm:p-6">
	{#if isTranscript}
		<TranscriptRenderer artifact={artifact as TranscriptArtifact} />
	{:else}
		<div class="text-sm text-gray-500 dark:text-gray-400">
			<p>Unknown artifact type: {artifact.kind}</p>
			<pre class="mt-2 overflow-auto rounded bg-gray-100 p-2 text-xs dark:bg-gray-800">
				{JSON.stringify(artifact, null, 2)}
			</pre>
		</div>
	{/if}
</Card>
