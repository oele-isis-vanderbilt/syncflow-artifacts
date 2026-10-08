<script lang="ts">
	import { Heading } from 'flowbite-svelte';
	import { resolve } from '$app/paths';
</script>

<header
	class="sticky top-0 z-50 border-b border-gray-200 bg-white dark:border-gray-700 dark:bg-gray-900"
>
	<div class="mx-auto flex max-w-screen-xl items-center px-4 py-4">
		<a href={resolve('/')} class="hover:opacity-80">
			<Heading tag="h1" class="text-xl font-bold text-primary-600 dark:text-primary-400">
				SyncFlow Artifacts
			</Heading>
		</a>
	</div>
</header>
