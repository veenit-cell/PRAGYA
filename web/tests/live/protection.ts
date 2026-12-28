/** Return Vercel automation headers only for a non-production Vercel URL. */
export function getPreviewProtectionHeaders(
	baseUrl: string,
	secret: string | undefined
): Record<string, string> {
	if (!secret) return {};
	let hostname: string;
	try {
		hostname = new URL(baseUrl).hostname.toLowerCase();
	} catch {
		return {};
	}
	if (
		!hostname.startsWith('pragya-web-git-') ||
		!hostname.endsWith('-veenitramteke-3246s-projects.vercel.app') ||
		hostname === 'pragya-web-seven.vercel.app'
	) return {};
	return {
		'x-vercel-protection-bypass': secret,
		'x-vercel-set-bypass-cookie': 'true'
	};
}
