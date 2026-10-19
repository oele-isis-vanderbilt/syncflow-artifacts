<script lang="ts">
	import { Button, Card } from 'flowbite-svelte';
	import { formatTimestamp } from '#lib/features/sessions/session-utils';
	import { TEST_PARTICIPANTS, TEST_SESSION_ID, TEST_SESSION_START } from './test-data';

	interface Props {
		/** The selected participant; clicking a participant sets it. */
		participantId: string;
	}

	let { participantId = $bindable() }: Props = $props();
</script>

<Card size="xl" class="p-4 sm:p-6">
	<div class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-lg font-semibold text-gray-900 dark:text-white">Test data</h2>
			<p class="text-sm text-gray-600 dark:text-gray-400">
				Session <code>{TEST_SESSION_ID}</code> holds 90–100 generated transcripts per participant,
				starting around {formatTimestamp(TEST_SESSION_START.getTime())}. It never expires and has no
				SyncFlow record.
			</p>
		</div>
		<div class="flex flex-col gap-2">
			<p class="text-sm font-medium text-gray-900 dark:text-white">Participants</p>
			<div class="flex flex-wrap gap-2">
				{#each TEST_PARTICIPANTS as id (id)}
					<Button
						size="xs"
						color={participantId === id ? 'primary' : 'alternative'}
						aria-pressed={participantId === id}
						onclick={() => (participantId = id)}
					>
						{id}
					</Button>
				{/each}
			</div>
		</div>
	</div>
</Card>
