<script lang="ts">
	import {
		Accordion,
		AccordionItem,
		Alert,
		Badge,
		Card,
		Spinner,
		Table,
		TableBody,
		TableBodyCell,
		TableBodyRow,
		TableHead,
		TableHeadCell
	} from 'flowbite-svelte';
	import type { SessionDetails } from '#lib/api/types';
	import { ApiError } from '#lib/api/client';
	import { formatDuration, formatTimestamp } from './session-utils';

	interface Props {
		sessionId: string;
		details: Promise<SessionDetails>;
	}

	let { sessionId, details }: Props = $props();

	function errorMessage(e: unknown): string {
		if (e instanceof ApiError && e.status === 404) return 'Session not found in SyncFlow.';
		return 'Could not load session details from SyncFlow.';
	}
</script>

{#await details}
	<Card size="xl" class="p-4 sm:p-6">
		<div class="flex items-center gap-3 text-gray-500 dark:text-gray-400">
			<Spinner size="6" />
			<span>Loading session {sessionId}…</span>
		</div>
	</Card>
{:then session}
	<Accordion>
		<AccordionItem headingTag="h2">
			{#snippet header()}
				<span class="flex flex-wrap items-center gap-x-4 gap-y-1">
					<span class="text-lg font-semibold text-gray-900 dark:text-white">{session.name}</span>
					<Badge color="primary">{session.status}</Badge>
					<span class="text-sm text-gray-500 dark:text-gray-400">
						Started {formatTimestamp(session.startedAt)} · {formatDuration(session.durationSecs)} ·
						{session.numParticipants}
						{session.numParticipants === 1 ? 'participant' : 'participants'}
					</span>
				</span>
			{/snippet}

			<div class="flex flex-col gap-4">
				{#if session.comments}
					<p class="text-gray-500 dark:text-gray-400">{session.comments}</p>
				{/if}

				<dl class="grid grid-cols-2 gap-4 md:grid-cols-3">
					<div>
						<dt class="text-sm text-gray-500 dark:text-gray-400">Session ID</dt>
						<dd class="break-all text-gray-900 dark:text-white">{session.id}</dd>
					</div>
					<div>
						<dt class="text-sm text-gray-500 dark:text-gray-400">Max participants</dt>
						<dd class="text-gray-900 dark:text-white">{session.maxParticipants}</dd>
					</div>
					<div>
						<dt class="text-sm text-gray-500 dark:text-gray-400">Recordings</dt>
						<dd class="text-gray-900 dark:text-white">{session.numRecordings}</dd>
					</div>
				</dl>

				{#if session.participants.length === 0}
					<p class="text-sm text-gray-500 dark:text-gray-400">No participants have joined yet.</p>
				{:else}
					<Table striped>
						<TableHead>
							<TableHeadCell>Identity</TableHeadCell>
							<TableHeadCell>Name</TableHeadCell>
							<TableHeadCell>Joined</TableHeadCell>
							<TableHeadCell>Left</TableHeadCell>
						</TableHead>
						<TableBody>
							{#each session.participants as participant (participant.id)}
								<TableBodyRow>
									<TableBodyCell>{participant.identity}</TableBodyCell>
									<TableBodyCell>{participant.name}</TableBodyCell>
									<TableBodyCell>{formatTimestamp(participant.joinedAt)}</TableBodyCell>
									<TableBodyCell>
										{participant.leftAt !== null ? formatTimestamp(participant.leftAt) : '—'}
									</TableBodyCell>
								</TableBodyRow>
							{/each}
						</TableBody>
					</Table>
				{/if}
			</div>
		</AccordionItem>
	</Accordion>
{:catch e}
	<Alert color="red">Session {sessionId}: {errorMessage(e)}</Alert>
{/await}
