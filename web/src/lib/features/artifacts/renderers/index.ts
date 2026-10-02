import type { Component } from 'svelte';
import type { ArtifactKind } from '#lib/api/types';
import TranscriptRenderer from './TranscriptRenderer.svelte';
import FallbackRenderer from './FallbackRenderer.svelte';

// Registry of artifact kind to renderer component
// Using explicit type to avoid complex generic inference
const renderers: Record<string, Component> = {
	transcript: TranscriptRenderer as Component
};

/**
 * Get the appropriate renderer component for an artifact kind.
 * Falls back to FallbackRenderer for unknown kinds.
 */
export function getRenderer(kind: ArtifactKind): Component {
	return renderers[kind] ?? (FallbackRenderer as Component);
}
