<script lang="ts">
	import { Breadcrumb, BreadcrumbItem, Button } from 'flowbite-svelte';
	import { resolve } from '$app/paths';
	import ArtifactQueryPanel from '#lib/features/artifacts/ArtifactQueryPanel.svelte';
	import SessionDetailsCard from '#lib/features/sessions/SessionDetailsCard.svelte';

	let { data } = $props();
</script>

<svelte:head><title>Session {data.sessionId} - SyncFlow Artifacts</title></svelte:head>

<!-- Fills <main>'s height so only the artifact list scrolls (see +layout.svelte). -->
<div class="mx-auto flex h-full max-w-screen-xl flex-col gap-6 px-4 py-6">
	<div class="flex flex-wrap items-center justify-between gap-4">
		<Breadcrumb>
			<BreadcrumbItem href="/" home>Sessions</BreadcrumbItem>
			<BreadcrumbItem>{data.sessionId}</BreadcrumbItem>
		</Breadcrumb>
		<div class="flex gap-2">
			<Button
				color="alternative"
				size="sm"
				href={resolve('/[sessionId]/monitor', { sessionId: data.sessionId })}
			>
				Monitor
			</Button>
			<Button
				color="alternative"
				size="sm"
				href={resolve('/[sessionId]/ws', { sessionId: data.sessionId })}
			>
				WebSocket console
			</Button>
		</div>
	</div>

	<SessionDetailsCard sessionId={data.sessionId} details={data.details} />

	<ArtifactQueryPanel sessionId={data.sessionId} />
</div>
