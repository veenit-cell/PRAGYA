import { validateApiProxyPath } from '#lib/utils/proxy.ts';
import type { RequestHandler } from './$types';

const env =
	(globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env ?? {};

const API_INTERNAL_URL = env.API_INTERNAL_URL ?? 'http://127.0.0.1:8080';
const API_BYPASS_SECRET = env.API_BYPASS_SECRET ?? '';

async function proxyRequest(
	method: string,
	path: string,
	url: URL,
	request: Request,
	fetchFn: typeof fetch
): Promise<Response> {
	const checked = validateApiProxyPath(path);
	if (!checked.ok) {
		return new Response(JSON.stringify({ error: checked.error, message: checked.message }), {
			status: checked.status,
			headers: { 'content-type': 'application/json' }
		});
	}

	const targetUrl = `${API_INTERNAL_URL}/${checked.normalizedPath}${url.search}`;
	const headers = new Headers();

	// Strict outbound header allowlist: never forward caller-spoofed x-forwarded-* or device context headers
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
	if (API_BYPASS_SECRET) {
		headers.set('x-vercel-protection-bypass', API_BYPASS_SECRET);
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
		const setCookies =
			typeof (upstream.headers as Headers & { getSetCookie?: () => string[] }).getSetCookie ===
			'function'
				? (upstream.headers as Headers & { getSetCookie: () => string[] }).getSetCookie()
				: [];
		if (setCookies.length > 0) {
			for (const cookie of setCookies) {
				responseHeaders.append('set-cookie', cookie);
			}
		} else {
			const setCookie = upstream.headers.get('set-cookie');
			if (setCookie) responseHeaders.set('set-cookie', setCookie);
		}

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
