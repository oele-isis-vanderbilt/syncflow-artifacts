<script lang="ts">
	import { Breadcrumb, BreadcrumbItem, Button } from 'flowbite-svelte';
	import { resolve } from '$app/paths';
	import MonitorPanel from '#lib/features/monitor/MonitorPanel.svelte';
	import { TEST_SESSION_ID } from '#lib/features/test-data/test-data';
</script>

<svelte:head><title>Monitor test data - SyncFlow Artifacts</title></svelte:head>

<div class="mx-auto flex max-w-screen-xl flex-col gap-6 px-4 py-6">
	<div class="flex flex-wrap items-center justify-between gap-4">
		<Breadcrumb>
			<BreadcrumbItem href={resolve('/')} home>Sessions</BreadcrumbItem>
			<BreadcrumbItem href={resolve('/test-data')}>Test data</BreadcrumbItem>
			<BreadcrumbItem>Monitor</BreadcrumbItem>
		</Breadcrumb>
		<!-- Opens in a new tab so traffic can be sent while this page keeps watching. -->
		<Button color="alternative" size="sm" href={resolve('/test-data/ws')} target="_blank">
			Open WebSocket console
		</Button>
	</div>

	<MonitorPanel sessionId={TEST_SESSION_ID} />
</div>
