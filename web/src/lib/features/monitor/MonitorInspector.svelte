<script lang="ts">
	import { Alert, Badge, Button, Card, Clipboard } from 'flowbite-svelte';
	import { ClipboardCheckOutline, ClipboardOutline, DownloadOutline } from 'flowbite-svelte-icons';
	import { downloadJson } from '#lib/features/artifacts/artifact-utils';
	import type { ReceivedEvent } from './timeline';
	import { formatClock } from './timeline';

	interface Props {
		selected: ReceivedEvent | null;
	}

	let { selected }: Props = $props();

	const json = $derived(selected ? JSON.stringify(selected.message, null, 2) : '');
	const event = $derived(selected?.message.event ?? null);
</script>

<Card size="xl" class="p-4 sm:p-6">
	{#if !selected || !event}
		<Alert color="primary">
			Click a dot to see the packet it was mirrored from. Left and right arrow keys step between
			requests.
		</Alert>
	{:else}
		<div class="mb-4 flex flex-wrap items-center justify-between gap-3">
			<div class="flex flex-wrap items-center gap-2">
				<Badge color={event.origin.transport === 'ws' ? 'primary' : 'gray'}>
					{event.origin.transport}
				</Badge>
				<Badge color="gray">{event.replica_id}</Badge>
				<Badge color={event.status >= 400 ? 'red' : 'green'}>{event.status}</Badge>
				<Badge color="gray">{event.latency_ms} ms</Badge>
				<Badge color="gray">{selected.message.artifacts.length} artifacts</Badge>
				{#if selected.message.missing.length > 0}
					<Badge color="yellow">{selected.message.missing.length} missing</Badge>
				{/if}
				<span class="font-mono text-xs text-gray-600 dark:text-gray-400">
					{formatClock(selected.servedAt)} · {event.request.participant_id}
				</span>
			</div>
			<div class="flex items-center gap-2">
				<Clipboard value={json} color="alternative" size="xs">
					{#snippet children(success)}
						{#if success}
							<ClipboardCheckOutline class="me-1 h-4 w-4" /> Copied
						{:else}
							<ClipboardOutline class="me-1 h-4 w-4" /> Copy
						{/if}
					{/snippet}
				</Clipboard>
				<Button
					color="alternative"
					size="xs"
					onclick={() => downloadJson(`monitor-${selected.message.id}.json`, selected.message)}
				>
					<DownloadOutline class="me-1 h-4 w-4" /> Download
				</Button>
			</div>
		</div>
		<pre
			class="max-h-96 overflow-auto rounded-lg bg-gray-50 p-4 font-mono text-xs text-gray-800 dark:bg-gray-900 dark:text-gray-200">{json}</pre>
	{/if}
</Card>
