<script lang="ts">
	import { Alert, Badge, Button, ButtonGroup, Card, Label, Range, Toggle } from 'flowbite-svelte';
	import { ZoomInOutline, ZoomOutOutline } from 'flowbite-svelte-icons';
	import type { SocketStatus } from '#lib/api/artifact-socket';
	import MonitorInspector from './MonitorInspector.svelte';
	import MonitorTimeline from './MonitorTimeline.svelte';
	import { MonitorState } from './monitor.svelte';
	import { ZOOM_LEVELS } from './timeline';

	interface Props {
		sessionId: string;
	}

	let { sessionId }: Props = $props();

	// The page remounts this component for a different session, so reading the prop once is fine.
	// svelte-ignore state_referenced_locally
	const monitor = new MonitorState(sessionId);

	const statusColor: Record<SocketStatus, 'green' | 'yellow' | 'gray' | 'red'> = {
		open: 'green',
		connecting: 'yellow',
		closed: 'gray',
		error: 'red'
	};
	const isOpen = $derived(monitor.status === 'open' || monitor.status === 'connecting');
	const zoomLabel = $derived(Number.isFinite(monitor.zoom) ? `${monitor.zoom} requests` : 'All');
	// The slider reads left = oldest, right = newest; offsets count back from the newest.
	const sliderValue = $derived(monitor.maxOffset - (monitor.follow ? 0 : monitor.offset));

	$effect(() => {
		monitor.connect();
		return () => monitor.disconnect();
	});
</script>

<div class="flex flex-col gap-6">
	<Card size="xl" class="p-4 sm:p-6">
		<div class="flex flex-wrap items-center justify-between gap-4">
			<div class="flex flex-col gap-1">
				<h2 class="text-lg font-semibold text-gray-900 dark:text-white">Live query monitor</h2>
				<p class="text-sm text-gray-600 dark:text-gray-400">
					Every artifact query for <code>{sessionId}</code>, from any client and replica, as it is
					served. Only queries made after connecting appear.
				</p>
			</div>
			<div class="flex items-center gap-3">
				<Badge color={statusColor[monitor.status]}>{monitor.status}</Badge>
				{#if isOpen}
					<Button color="alternative" size="sm" onclick={() => monitor.disconnect()}>
						Disconnect
					</Button>
				{:else}
					<Button color="primary" size="sm" onclick={() => monitor.connect()}>Connect</Button>
				{/if}
			</div>
		</div>
	</Card>

	<Card size="xl" class="p-4 sm:p-6">
		<div class="mb-4 flex flex-col gap-4">
			<div class="flex flex-wrap items-center justify-between gap-4">
				<p class="text-sm text-gray-600 dark:text-gray-400">
					{monitor.events.length} requests · {monitor.clientCount} clients
					{#if monitor.lagged.length > 0}
						· {monitor.lagged.length} lagged ({monitor.missedTotal} missed)
					{/if}
				</p>
				<div class="flex flex-wrap items-center gap-4">
					<ButtonGroup>
						<Button
							size="sm"
							color="alternative"
							aria-label="Zoom in: fewer requests"
							disabled={monitor.zoom === ZOOM_LEVELS[0]}
							onclick={() => monitor.zoomIn()}
						>
							<ZoomInOutline class="h-4 w-4" />
						</Button>
						<Button size="sm" color="alternative" disabled>{zoomLabel}</Button>
						<Button
							size="sm"
							color="alternative"
							aria-label="Zoom out: more requests"
							disabled={!Number.isFinite(monitor.zoom)}
							onclick={() => monitor.zoomOut()}
						>
							<ZoomOutOutline class="h-4 w-4" />
						</Button>
						<Button
							size="sm"
							color="alternative"
							disabled={!Number.isFinite(monitor.zoom)}
							onclick={() => monitor.showAll()}
						>
							All
						</Button>
					</ButtonGroup>
					<Toggle
						checked={monitor.follow}
						onchange={(ev) => monitor.setFollow((ev.currentTarget as HTMLInputElement).checked)}
					>
						Follow live
					</Toggle>
					<Button
						color="alternative"
						size="sm"
						disabled={monitor.events.length === 0}
						onclick={() => monitor.clear()}
					>
						Clear
					</Button>
				</div>
			</div>
			{#if monitor.maxOffset > 0}
				<div class="flex flex-col gap-1">
					<Label for="monitor-scroll">Scroll back through older requests</Label>
					<Range
						id="monitor-scroll"
						min={0}
						max={monitor.maxOffset}
						value={sliderValue}
						oninput={(ev) =>
							monitor.scrollTo(
								monitor.maxOffset - Number((ev.currentTarget as HTMLInputElement).value)
							)}
					/>
				</div>
			{/if}
		</div>

		{#if monitor.status === 'error'}
			<Alert color="red" class="mb-4">
				Connection failed. Check that the server is running and mirroring is enabled, then
				reconnect.
			</Alert>
		{/if}
		{#if monitor.lagged.length > 0}
			<Alert color="yellow" class="mb-4">
				This page fell behind {monitor.lagged.length} times and skipped {monitor.missedTotal}
				requests. Dashed lines mark where.
			</Alert>
		{/if}
		{#if monitor.events.length === 0}
			<Alert color="primary">
				No requests yet. Queries for this session made from now on will appear here.
			</Alert>
		{:else}
			<MonitorTimeline
				layout={monitor.layout}
				selectedId={monitor.selectedId}
				onselect={(id) => monitor.select(id)}
				onstep={(direction) => monitor.step(direction)}
			/>
		{/if}
	</Card>

	<MonitorInspector selected={monitor.selected} />
</div>
