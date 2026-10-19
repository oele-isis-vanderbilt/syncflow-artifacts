<script lang="ts">
	import { Badge, P, Heading } from 'flowbite-svelte';
	import type { TranscriptArtifact } from '#lib/api/types';

	interface Props {
		artifact: TranscriptArtifact;
	}

	let { artifact }: Props = $props();

	const formattedTime = $derived(
		artifact.timestamp_utc ? new Date(artifact.timestamp_utc).toLocaleString() : 'Unknown time'
	);

	const confidencePercent = $derived((artifact.confidence * 100).toFixed(1));
</script>

<div class="flex flex-col gap-3">
	<div class="flex items-center justify-between">
		<Heading tag="h5" class="text-lg">Transcript</Heading>
		<div class="flex items-center gap-2">
			{#if artifact.is_final}
				<Badge color="green">Final</Badge>
			{:else}
				<Badge color="yellow">Interim</Badge>
			{/if}
			{#if artifact.language_code}
				<Badge color="primary">{artifact.language_code}</Badge>
			{/if}
		</div>
	</div>

	<P class="text-gray-700 dark:text-gray-300">{artifact.transcript}</P>

	<div class="flex flex-wrap gap-x-4 gap-y-1 text-sm text-gray-500 dark:text-gray-400">
		<span>Time: {formattedTime}</span>
		<span>Confidence: {confidencePercent}%</span>
		{#if artifact.speaker_label}
			<span>Speaker: {artifact.speaker_label}</span>
		{/if}
		<span>Participant: {artifact.participant_id}</span>
		{#if artifact.participant_identity}
			<span title="LiveKit identity">Identity: {artifact.participant_identity}</span>
		{/if}
	</div>

	{#if artifact.words.length > 0}
		<details class="mt-2">
			<summary
				class="cursor-pointer text-sm text-primary-600 hover:underline dark:text-primary-400"
			>
				Show word-level details ({artifact.words.length} words)
			</summary>
			<div class="mt-2 flex flex-wrap gap-1">
				{#each artifact.words as word (word.word + word.start_time)}
					<span
						class="rounded bg-gray-100 px-1 py-0.5 text-xs dark:bg-gray-800"
						title={`${word.start_time.toFixed(2)}s - ${word.end_time.toFixed(2)}s (${(word.confidence * 100).toFixed(0)}%)`}
					>
						{word.word}
					</span>
				{/each}
			</div>
		</details>
	{/if}
</div>
