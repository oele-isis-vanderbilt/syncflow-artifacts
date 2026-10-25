<script lang="ts">
	import { Breadcrumb, BreadcrumbItem, Button } from 'flowbite-svelte';
	import { resolve } from '$app/paths';
	import WsConsole from '#lib/features/ws-console/WsConsole.svelte';
	import TestDataCard from '#lib/features/test-data/TestDataCard.svelte';
	import { TEST_PARTICIPANTS, TEST_SESSION_ID } from '#lib/features/test-data/test-data';

	let participantId = $state(TEST_PARTICIPANTS[0]);
</script>

<svelte:head><title>WebSocket console test data - SyncFlow Artifacts</title></svelte:head>

<div class="mx-auto flex max-w-screen-xl flex-col gap-6 px-4 py-6">
	<div class="flex flex-wrap items-center justify-between gap-4">
		<Breadcrumb>
			<BreadcrumbItem href={resolve('/')} home>Sessions</BreadcrumbItem>
			<BreadcrumbItem href={resolve('/test-data')}>Test data</BreadcrumbItem>
			<BreadcrumbItem>WebSocket</BreadcrumbItem>
		</Breadcrumb>
		<!-- A new tab, so the monitor keeps watching while packets are sent from here. -->
		<Button color="alternative" size="sm" href={resolve('/test-data/monitor')} target="_blank">
			Monitor
		</Button>
	</div>

	<TestDataCard bind:participantId />

	<WsConsole sessionId={TEST_SESSION_ID} bind:participantId />
</div>
