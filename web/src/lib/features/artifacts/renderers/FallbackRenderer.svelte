<script lang="ts">
	import { P } from 'flowbite-svelte';
	import type { Artifact } from '#lib/api/types';

	interface Props {
		artifact: Artifact;
	}

	let { artifact }: Props = $props();
</script>

<div>
	<P class="text-sm text-gray-500 dark:text-gray-400">Unknown artifact type: {artifact.kind}</P>
	<pre class="mt-2 overflow-auto rounded bg-gray-100 p-2 text-xs dark:bg-gray-800">
		{JSON.stringify(artifact, null, 2)}
	</pre>
</div>
