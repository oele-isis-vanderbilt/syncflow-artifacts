import type { PageLoad } from './$types';
import { getSessionDetails } from '#lib/api/client';

export const prerender = false;
export const csr = true;

export const load: PageLoad = ({ params, fetch }) => {
	// Not awaited: the page renders immediately and the details card shows its own
	// loading and error states, so a SyncFlow outage doesn't block artifact queries.
	const details = getSessionDetails(params.sessionId, fetch);
	// The card's {#await} handles the rejection; this only prevents an unhandled-rejection warning.
	details.catch(() => {});
	return { sessionId: params.sessionId, details };
};
