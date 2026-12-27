const ALLOWED_PREFIXES = [
	/^health$/,
	/^ready$/,
	/^intake$/,
	/^auth\/(login|logout|me)$/,
	/^counsellors$/,
	/^manager\/analytics$/,
	/^leads$/,
	/^leads\/[A-Za-z0-9-]+(?:\/(?:stage|assign|timeline|actions|tasks|duplicate-review))?$/,
	/^leads\/[A-Za-z0-9-]+\/tasks\/[A-Za-z0-9-]+\/complete$/,
	/^manager\/(?:audit|risk)$/,
	/^manager\/risk\/[A-Za-z0-9-]+$/,
	/^callbacks\/[a-z_]+$/
];

export type ProxyPathCheck =
	| { ok: true; normalizedPath: string }
	| { ok: false; status: 400 | 404; error: string; message: string };

/**
 * Normalize and validate SvelteKit same-origin `/api/*` proxy target paths against the
 * published PRAGYA OpenAPI surface so catch-all proxy routes cannot traverse or SSRF.
 */
export function validateApiProxyPath(rawPath: string): ProxyPathCheck {
	let decoded = rawPath;
	try {
		decoded = decodeURIComponent(rawPath);
	} catch {
		return {
			ok: false,
			status: 400,
			error: 'invalid_api_path',
			message: 'Malformed percent-encoding in API proxy path.'
		};
	}

	const trimmed = decoded.replace(/^\/+/, '').replace(/\/+$/, '');
	if (
		!trimmed ||
		trimmed.includes('..') ||
		trimmed.includes('\\') ||
		trimmed.includes('@') ||
		trimmed.includes('://') ||
		/[\s\x00-\x1f\x7f]/.test(trimmed)
	) {
		return {
			ok: false,
			status: 400,
			error: 'invalid_api_path',
			message: 'Invalid API proxy path.'
		};
	}

	for (const pattern of ALLOWED_PREFIXES) {
		if (pattern.test(trimmed)) {
			return { ok: true, normalizedPath: trimmed };
		}
	}

	return {
		ok: false,
		status: 404,
		error: 'unknown_api_route',
		message: 'Requested API route is not part of the PRAGYA contract.'
	};
}
