<script lang="ts">
	import { Breadcrumb, BreadcrumbItem } from 'flowbite-svelte';
	import { resolve } from '$app/paths';
	import MonitorPanel from '#lib/features/monitor/MonitorPanel.svelte';

	let { data } = $props();
</script>

<svelte:head><title>Monitor {data.sessionId} - SyncFlow Artifacts</title></svelte:head>

<div class="mx-auto flex max-w-screen-xl flex-col gap-6 px-4 py-6">
	<Breadcrumb>
		<BreadcrumbItem href={resolve('/')} home>Sessions</BreadcrumbItem>
		<BreadcrumbItem href={resolve('/[sessionId]', { sessionId: data.sessionId })}>
			{data.sessionId}
		</BreadcrumbItem>
		<BreadcrumbItem>Monitor</BreadcrumbItem>
	</Breadcrumb>

	{#key data.sessionId}
		<MonitorPanel sessionId={data.sessionId} />
	{/key}
</div>
