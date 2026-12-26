import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';

const API_INTERNAL_URL =
	(globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env
		?.API_INTERNAL_URL ?? 'http://127.0.0.1:8080';

export const GET: RequestHandler = async ({ fetch }) => {
	try {
		const res = await fetch(`${API_INTERNAL_URL}/health`);
		const data = await res.json();
		return json(data, { status: res.status });
	} catch {
		return json(
			{
				status: 'unreachable',
				service: 'pragya-api',
				database: 'unknown',
				error: 'Unable to reach internal API /health endpoint'
			},
			{ status: 503 }
		);
	}
};
