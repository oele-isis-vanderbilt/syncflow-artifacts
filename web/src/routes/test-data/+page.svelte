<script lang="ts">
	import { Breadcrumb, BreadcrumbItem, Button } from 'flowbite-svelte';
	import { resolve } from '$app/paths';
	import ArtifactQueryPanel from '#lib/features/artifacts/ArtifactQueryPanel.svelte';
	import TestDataCard from '#lib/features/test-data/TestDataCard.svelte';
	import { TEST_PARTICIPANTS, TEST_SESSION_ID } from '#lib/features/test-data/test-data';

	let participantId = $state(TEST_PARTICIPANTS[0]);
</script>

<svelte:head><title>Test data - SyncFlow Artifacts</title></svelte:head>

<!-- Fills <main>'s height so only the artifact list scrolls (see +layout.svelte). -->
<div class="mx-auto flex h-full max-w-screen-xl flex-col gap-6 px-4 py-6">
	<div class="flex flex-wrap items-center justify-between gap-4">
		<Breadcrumb>
			<BreadcrumbItem href={resolve('/')} home>Sessions</BreadcrumbItem>
			<BreadcrumbItem>Test data</BreadcrumbItem>
		</Breadcrumb>
		<div class="flex gap-2">
			<Button color="alternative" size="sm" href={resolve('/test-data/monitor')} target="_blank">
				Monitor
			</Button>
			<Button color="alternative" size="sm" href={resolve('/test-data/ws')}
				>WebSocket console</Button
			>
		</div>
	</div>

	<TestDataCard bind:participantId />

	<ArtifactQueryPanel sessionId={TEST_SESSION_ID} bind:participantId />
</div>
