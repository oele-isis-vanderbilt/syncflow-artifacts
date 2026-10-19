<script lang="ts">
	import { Heading, P, Alert, Button } from 'flowbite-svelte';
	import { resolve } from '$app/paths';
	import SessionsTable from '#lib/features/sessions/SessionsTable.svelte';

	let { data } = $props();

	const hasNoSessions = $derived(data.sessions.length === 0);
</script>

<svelte:head><title>SyncFlow Artifacts</title></svelte:head>

<div class="mx-auto flex max-w-screen-xl flex-col gap-6 px-4 py-12">
	<div class="flex flex-wrap items-center justify-between gap-4">
		<Heading tag="h2" class="w-auto text-2xl md:text-3xl">Sessions</Heading>
		<Button color="alternative" size="sm" href={resolve('/test-data')}>Test data</Button>
	</div>
	<P class="text-gray-500 dark:text-gray-400">
		Browse sessions and query artifacts recorded from them.
	</P>

	{#if hasNoSessions}
		<Alert color="primary">No sessions found. Sessions will appear here when available.</Alert>
	{:else}
		<SessionsTable sessions={data.sessions} />
	{/if}
</div>
