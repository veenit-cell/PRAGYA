/** Select a platform-trusted client address for the server-to-server API proof.
 *
 * Vercel overwrites its `x-vercel-forwarded-for` and `x-real-ip` request headers
 * with the visitor address. A comma-separated chain is rejected so a proxy list
 * can never be signed ambiguously. Outside Vercel, use SvelteKit's socket-derived
 * address and ignore caller-supplied forwarding headers.
 */
export function resolveClientIp(
	isVercel: boolean,
	headers: Pick<Headers, 'get'>,
	getClientAddress: () => string
): string | null {
	const singleAddress = (value: string | null | undefined): string | null => {
		const address = value?.trim();
		return address && !address.includes(',') && !/\s/.test(address) ? address : null;
	};

	if (!isVercel) return singleAddress(getClientAddress());

	return (
		singleAddress(headers.get('x-vercel-forwarded-for')) ??
		singleAddress(headers.get('x-real-ip')) ??
		singleAddress(getClientAddress())
	);
}
