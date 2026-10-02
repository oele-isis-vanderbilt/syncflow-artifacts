<script lang="ts">
	import { Button, Card } from 'flowbite-svelte';
	import FormField from '#lib/components/ui/FormField.svelte';
	import DateTimePicker from '#lib/components/ui/DateTimePicker.svelte';

	interface Props {
		participantId: string;
		startDate: Date | null;
		endDate: Date | null;
		isLoading: boolean;
		onquery: () => void;
	}

	let {
		participantId = $bindable(),
		startDate = $bindable(),
		endDate = $bindable(),
		isLoading,
		onquery
	}: Props = $props();

	const canSubmit = $derived(participantId.trim().length > 0 && !isLoading);
</script>

<Card size="xl" class="p-4 sm:p-6">
	<form
		onsubmit={(e) => {
			e.preventDefault();
			onquery();
		}}
		class="flex flex-col gap-4"
	>
		<div class="flex flex-col gap-4 md:flex-row md:items-start">
			<div class="flex-1">
				<FormField
					id="participant-id"
					label="Participant ID"
					bind:value={participantId}
					placeholder="Enter participant ID"
					required
				/>
			</div>
			<div class="flex-1">
				<DateTimePicker
					id="start-time"
					label="Start Time"
					bind:value={startDate}
					helper="Optional: filter from this time"
				/>
			</div>
			<div class="flex-1">
				<DateTimePicker
					id="end-time"
					label="End Time"
					bind:value={endDate}
					helper="Optional: filter until this time"
				/>
			</div>
		</div>

		<div class="flex justify-end">
			<Button type="submit" color="primary" disabled={!canSubmit}>
				{isLoading ? 'Querying...' : 'Query Artifacts'}
			</Button>
		</div>
	</form>
</Card>
