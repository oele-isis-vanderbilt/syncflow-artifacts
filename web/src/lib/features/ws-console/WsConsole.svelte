<script lang="ts">
	import {
		Alert,
		Badge,
		Button,
		Card,
		Table,
		TableBody,
		TableBodyCell,
		TableBodyRow,
		TableHead,
		TableHeadCell
	} from 'flowbite-svelte';
	import type { ArtifactRequest } from '#lib/api/types';
	import type { SocketStatus } from '#lib/api/artifact-socket';
	import FormField from '#lib/components/ui/FormField.svelte';
	import ArtifactQueryForm from '#lib/features/artifacts/ArtifactQueryForm.svelte';
	import ArtifactList from '#lib/features/artifacts/ArtifactList.svelte';
	import {
		artifactsFilename,
		downloadJson,
		newestFirst
	} from '#lib/features/artifacts/artifact-utils';
	import { WsConsoleState, type PacketEntry } from './ws-console.svelte';

	interface Props {
		sessionId: string;
		/** Bindable, so a page can pick the participant (e.g. from a list of known IDs). */
		participantId?: string;
	}

	let { sessionId, participantId = $bindable('') }: Props = $props();

	const ws = new WsConsoleState();

	let startDate = $state<Date | null>(null);
	let endDate = $state<Date | null>(null);
	// Number inputs bind back a number, or null when empty, despite FormField's string type.
	// Empty delay means "use the server default".
	let delayInput = $state<string | number | null>('');
	let burstInput = $state<string | number | null>('1');

	/** The delay to send: null for the server default, NaN when the input is invalid. */
	const delayMs = $derived.by(() => {
		const text = String(delayInput ?? '').trim();
		if (text === '') return null;
		const value = Number(text);
		return value >= 0 ? Math.trunc(value) : NaN;
	});
	const delayError = $derived(Number.isNaN(delayMs) ? 'Enter 0 or more' : undefined);
	const burst = $derived(Math.min(Math.max(Math.trunc(Number(burstInput)) || 1, 1), 50));
	const isOpen = $derived(ws.status === 'open');

	const statusColor: Record<SocketStatus, 'green' | 'yellow' | 'gray' | 'red'> = {
		open: 'green',
		connecting: 'yellow',
		closed: 'gray',
		error: 'red'
	};

	$effect(() => {
		ws.connect();
		return () => ws.disconnect();
	});

	function handleSend() {
		if (!participantId.trim() || delayError) return;
		const request: ArtifactRequest = {
			kind: 'transcript',
			session_id: sessionId,
			participant_id: participantId.trim(),
			start_ts: startDate ? BigInt(startDate.getTime()) : null,
			end_ts: endDate ? BigInt(endDate.getTime()) : null
		};
		ws.send(request, delayMs, burst);
	}

	function handleDownload() {
		const packet = ws.selected;
		if (!packet) return;
		downloadJson(artifactsFilename(packet.request), newestFirst(packet.artifacts));
	}

	function latency(packet: PacketEntry): string {
		return packet.receivedAt === null ? '…' : `${Math.round(packet.receivedAt - packet.sentAt)} ms`;
	}

	const stateColor = { pending: 'yellow', ok: 'green', error: 'red' } as const;
</script>

<div class="flex flex-col gap-6">
	<Card size="xl" class="p-4 sm:p-6">
		<div class="flex flex-wrap items-center justify-between gap-4">
			<div class="flex flex-col gap-1">
				<h2 class="text-lg font-semibold text-gray-900 dark:text-white">WebSocket console</h2>
				<p class="text-sm text-gray-600 dark:text-gray-400">
					Requests go to <code>/api/artifacts/ws</code>, wait their delay, and come back tagged with
					their packet id.
				</p>
			</div>
			<div class="flex items-center gap-3">
				<Badge color={statusColor[ws.status]}>{ws.status}</Badge>
				{#if isOpen || ws.status === 'connecting'}
					<Button color="alternative" size="sm" onclick={() => ws.disconnect()}>Disconnect</Button>
				{:else}
					<Button color="primary" size="sm" onclick={() => ws.connect()}>Connect</Button>
				{/if}
			</div>
		</div>
	</Card>

	<ArtifactQueryForm
		bind:participantId
		bind:startDate
		bind:endDate
		isLoading={false}
		disabled={!isOpen || !!delayError}
		submitLabel={burst > 1 ? `Send ${burst} packets` : 'Send packet'}
		onquery={handleSend}
	>
		<div class="flex flex-col gap-4 md:flex-row md:items-start">
			<div class="flex-1">
				<FormField
					id="delay-ms"
					label="Delay (ms)"
					type="number"
					bind:value={delayInput as string}
					placeholder="Server default"
					helper="Optional: overrides the server's delay, capped by max_delay_ms"
					error={delayError}
				/>
			</div>
			<div class="flex-1">
				<FormField
					id="burst"
					label="Burst"
					type="number"
					bind:value={burstInput as string}
					helper="Packets to send at once (1–50), to see queueing and out-of-order replies"
				/>
			</div>
		</div>
	</ArtifactQueryForm>

	<Card size="xl" class="p-4 sm:p-6">
		<div class="mb-4 flex items-center justify-between">
			<p class="text-sm text-gray-600 dark:text-gray-400">
				{ws.packets.length} packets · {ws.pendingCount} pending
			</p>
			<Button
				color="alternative"
				size="sm"
				disabled={ws.packets.length === 0}
				onclick={() => ws.clear()}
			>
				Clear finished
			</Button>
		</div>
		{#if ws.status === 'error'}
			<Alert color="red" class="mb-4">
				Connection failed. Check that the server is running, then reconnect.
			</Alert>
		{/if}
		{#if ws.packets.length === 0}
			<Alert color="primary">No packets sent yet. Fill in a participant and send one.</Alert>
		{:else}
			<div class="max-h-96 overflow-y-auto">
				<Table striped>
					<TableHead>
						<TableHeadCell>Packet</TableHeadCell>
						<TableHeadCell>Delay</TableHeadCell>
						<TableHeadCell>Latency</TableHeadCell>
						<TableHeadCell>Result</TableHeadCell>
						<TableHeadCell><span class="sr-only">View</span></TableHeadCell>
					</TableHead>
					<TableBody>
						{#each ws.packets as packet (packet.packetId)}
							<TableBodyRow>
								<TableBodyCell class="font-mono text-xs" title={packet.packetId}>
									{packet.packetId.slice(0, 8)}
								</TableBodyCell>
								<TableBodyCell>
									{packet.delayMs === null ? 'default' : `${packet.delayMs} ms`}
								</TableBodyCell>
								<TableBodyCell>{latency(packet)}</TableBodyCell>
								<TableBodyCell>
									<Badge color={stateColor[packet.state]}>
										{#if packet.state === 'ok'}
											{packet.artifacts.length} artifacts
										{:else if packet.state === 'error'}
											{packet.error}
										{:else}
											pending
										{/if}
									</Badge>
								</TableBodyCell>
								<TableBodyCell>
									<Button
										size="xs"
										color={ws.selectedId === packet.packetId ? 'primary' : 'alternative'}
										disabled={packet.state !== 'ok'}
										onclick={() => (ws.selectedId = packet.packetId)}
									>
										View
									</Button>
								</TableBodyCell>
							</TableBodyRow>
						{/each}
					</TableBody>
				</Table>
			</div>
		{/if}
	</Card>

	{#if ws.selected}
		<div class="flex flex-col gap-2">
			<p class="text-sm text-gray-600 dark:text-gray-400">
				Artifacts for packet <code>{ws.selected.packetId}</code>
			</p>
			<ArtifactList
				artifacts={ws.selected.artifacts}
				isLoading={false}
				error={null}
				hasQueried
				ondownload={handleDownload}
			/>
		</div>
	{/if}
</div>
