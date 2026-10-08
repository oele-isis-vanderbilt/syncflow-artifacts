<script lang="ts">
	import {
		Table,
		TableHead,
		TableHeadCell,
		TableBody,
		TableBodyRow,
		TableBodyCell
	} from 'flowbite-svelte';
	import type { SessionRecord } from '#lib/api/types';
	import StatusBadge from '#lib/components/ui/StatusBadge.svelte';
	import { formatTimestamp, isActiveSession } from './session-utils';
	import { resolve } from '$app/paths';

	interface Props {
		sessions: SessionRecord[];
	}

	let { sessions }: Props = $props();

	function getSessionLink(sessionId: string): string {
		let resolved = resolve('/[sessionId]', { sessionId });
		console.log(`Resolved session link for ${sessionId}: ${resolved}`);
		return resolved;
	}
</script>

<Table striped>
	<TableHead>
		<TableHeadCell>Session ID</TableHeadCell>
		<TableHeadCell>Status</TableHeadCell>
		<TableHeadCell>Participant</TableHeadCell>
		<TableHeadCell>Started</TableHeadCell>
		<TableHeadCell>Ended</TableHeadCell>
	</TableHead>
	<TableBody>
		{#each sessions as session (session.sessionId)}
			<TableBodyRow>
				<TableBodyCell>
					{#if isActiveSession(session.status)}
						<a
							href={getSessionLink(session.sessionId)}
							class="text-primary-600 hover:underline dark:text-primary-400"
						>
							{session.sessionId}
						</a>
					{:else}
						<span class="text-gray-500 dark:text-gray-400">{session.sessionId}</span>
					{/if}
				</TableBodyCell>
				<TableBodyCell>
					<StatusBadge status={session.status} />
				</TableBodyCell>
				<TableBodyCell>{session.participantName ?? session.participantId}</TableBodyCell>
				<TableBodyCell>{formatTimestamp(session.startedAt)}</TableBodyCell>
				<TableBodyCell>
					{session.endedAt ? formatTimestamp(session.endedAt) : '—'}
				</TableBodyCell>
			</TableBodyRow>
		{/each}
	</TableBody>
</Table>
