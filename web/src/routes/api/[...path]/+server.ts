import type { RequestHandler } from './$types';

const API_INTERNAL_URL =
	(globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env
		?.API_INTERNAL_URL ?? 'http://127.0.0.1:8080';

async function proxyRequest(
	method: string,
	path: string,
	url: URL,
	request: Request,
	fetchFn: typeof fetch
): Promise<Response> {
	const targetUrl = `${API_INTERNAL_URL}/${path}${url.search}`;
	const headers = new Headers();

	const forwardHeaders = [
		'accept',
		'content-type',
		'cookie',
		'x-csrf-token',
		'x-idempotency-key'
	];
	for (const name of forwardHeaders) {
		const value = request.headers.get(name);
		if (value) headers.set(name, value);
	}

	const hasBody = method !== 'GET' && method !== 'HEAD';
	const body = hasBody ? await request.text() : undefined;

	try {
		const upstream = await fetchFn(targetUrl, {
			method,
			headers,
			body
		});
		const responseHeaders = new Headers();
		const contentType = upstream.headers.get('content-type');
		if (contentType) responseHeaders.set('content-type', contentType);
		const setCookie = upstream.headers.get('set-cookie');
		if (setCookie) responseHeaders.set('set-cookie', setCookie);

		const text = await upstream.text();
		return new Response(text, {
			status: upstream.status,
			headers: responseHeaders
		});
	} catch {
		return new Response(
			JSON.stringify({
				error: 'api_unavailable',
				message: 'Unable to reach internal PRAGYA API service'
			}),
			{
				status: 503,
				headers: { 'content-type': 'application/json' }
			}
		);
	}
}

export const GET: RequestHandler = ({ params, url, request, fetch }) =>
	proxyRequest('GET', params.path, url, request, fetch);

export const POST: RequestHandler = ({ params, url, request, fetch }) =>
	proxyRequest('POST', params.path, url, request, fetch);

export const PATCH: RequestHandler = ({ params, url, request, fetch }) =>
	proxyRequest('PATCH', params.path, url, request, fetch);

export const PUT: RequestHandler = ({ params, url, request, fetch }) =>
	proxyRequest('PUT', params.path, url, request, fetch);

export const DELETE: RequestHandler = ({ params, url, request, fetch }) =>
	proxyRequest('DELETE', params.path, url, request, fetch);
