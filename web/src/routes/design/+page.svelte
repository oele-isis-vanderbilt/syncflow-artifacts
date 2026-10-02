<script lang="ts">
	import {
		Alert,
		Badge,
		Button,
		Card,
		DarkMode,
		Heading,
		P,
		Spinner,
		Toggle
	} from 'flowbite-svelte';
	import { InfoCircleOutline } from 'flowbite-svelte-icons';
	import FormField from '#lib/components/ui/FormField.svelte';

	const shades = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];
	// Full class names so Tailwind generates them.
	const swatches: Record<string, string[]> = {
		primary: [
			'bg-primary-50',
			'bg-primary-100',
			'bg-primary-200',
			'bg-primary-300',
			'bg-primary-400',
			'bg-primary-500',
			'bg-primary-600',
			'bg-primary-700',
			'bg-primary-800',
			'bg-primary-900',
			'bg-primary-950'
		],
		secondary: [
			'bg-secondary-50',
			'bg-secondary-100',
			'bg-secondary-200',
			'bg-secondary-300',
			'bg-secondary-400',
			'bg-secondary-500',
			'bg-secondary-600',
			'bg-secondary-700',
			'bg-secondary-800',
			'bg-secondary-900',
			'bg-secondary-950'
		],
		gray: [
			'bg-gray-50',
			'bg-gray-100',
			'bg-gray-200',
			'bg-gray-300',
			'bg-gray-400',
			'bg-gray-500',
			'bg-gray-600',
			'bg-gray-700',
			'bg-gray-800',
			'bg-gray-900',
			'bg-gray-950'
		]
	};

	let email = $state('');
</script>

<svelte:head><title>Design system</title></svelte:head>

<main class="mx-auto flex max-w-screen-xl flex-col gap-12 px-4 py-12">
	<header class="flex items-center justify-between">
		<div>
			<Heading tag="h1" class="text-3xl md:text-4xl">Design system</Heading>
			<P class="text-gray-500 dark:text-gray-400"
				>Tokens and components in use. Source: web/src/routes/layout.css + web/docs/design-system.md</P
			>
		</div>
		<DarkMode />
	</header>

	<section class="flex flex-col gap-6">
		<Heading tag="h2" class="text-2xl">Color</Heading>
		{#each Object.entries(swatches) as [name, classes] (name)}
			<div class="flex flex-col gap-2">
				<span class="text-sm font-medium">{name}</span>
				<div class="grid grid-cols-11 gap-1">
					{#each classes as cls, i (cls)}
						<div class="flex flex-col items-center gap-1">
							<div
								class="h-10 w-full rounded-lg border border-gray-200 dark:border-gray-700 {cls}"
							></div>
							<span class="text-xs text-gray-500 dark:text-gray-400">{shades[i]}</span>
						</div>
					{/each}
				</div>
			</div>
		{/each}
	</section>

	<section class="flex flex-col gap-4">
		<Heading tag="h2" class="text-2xl">Typography</Heading>
		<Heading tag="h1" class="text-3xl md:text-4xl">Page title</Heading>
		<Heading tag="h2" class="text-2xl">Section title</Heading>
		<Heading tag="h5" class="text-xl">Card title</Heading>
		<P>Body text. The quick brown fox jumps over the lazy dog.</P>
		<P class="text-sm text-gray-500 dark:text-gray-400">Muted small text.</P>
	</section>

	<section class="flex flex-col gap-4">
		<Heading tag="h2" class="text-2xl">Buttons</Heading>
		<div class="flex flex-wrap gap-4">
			<Button color="primary">Primary</Button>
			<Button color="alternative">Secondary</Button>
			<Button color="red">Destructive</Button>
			<Button color="primary" disabled>Disabled</Button>
			<Button color="primary" size="sm">Small</Button>
			<Button color="primary"><Spinner class="me-2" size="4" color="gray" />Loading</Button>
		</div>
	</section>

	<section class="flex flex-col gap-4">
		<Heading tag="h2" class="text-2xl">Forms</Heading>
		<div class="grid max-w-md gap-6">
			<FormField
				id="email"
				label="Email"
				type="email"
				placeholder="you@example.com"
				bind:value={email}
				helper="We'll never share it."
			/>
			<FormField
				id="email-err"
				label="Email (error)"
				value="not-an-email"
				error="Enter a valid email address."
			/>
			<Toggle checked>Notifications</Toggle>
		</div>
	</section>

	<section class="flex flex-col gap-4">
		<Heading tag="h2" class="text-2xl">Feedback & status</Heading>
		<Alert color="primary">
			{#snippet icon()}<InfoCircleOutline class="h-5 w-5" />{/snippet}
			Informational alert using the primary color.
		</Alert>
		<Alert color="red">Something went wrong.</Alert>
		<Alert color="green">Saved successfully.</Alert>
		<div class="flex gap-2">
			<Badge color="primary">Primary</Badge>
			<Badge color="green">Active</Badge>
			<Badge color="yellow">Pending</Badge>
			<Badge color="red">Failed</Badge>
		</div>
	</section>

	<section class="flex flex-col gap-4">
		<Heading tag="h2" class="text-2xl">Cards</Heading>
		<div class="grid gap-6 md:grid-cols-3">
			{#each [1, 2, 3] as n (n)}
				<Card class="p-4 sm:p-6">
					<Heading tag="h5" class="mb-2 text-xl">Card {n}</Heading>
					<P class="mb-4 text-gray-500 dark:text-gray-400">Standard card padding and type.</P>
					<Button color="primary" size="sm">Action</Button>
				</Card>
			{/each}
		</div>
	</section>
</main>
