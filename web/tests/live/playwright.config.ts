import path from 'node:path';
import { fileURLToPath } from 'node:url';
import rootConfig from '../../playwright.config';
import { getPreviewProtectionHeaders } from './protection.ts';

const liveConfigDir = path.dirname(fileURLToPath(import.meta.url));
const webRoot = path.resolve(liveConfigDir, '../..');
const previewHeaders = getPreviewProtectionHeaders(
	rootConfig.use.baseURL,
	(globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env
		?.PRAGYA_VERCEL_PREVIEW_BYPASS_SECRET
);
const configuredHeaders = (
	rootConfig.use as typeof rootConfig.use & { extraHTTPHeaders?: Record<string, string> }
).extraHTTPHeaders;

export default {
	...rootConfig,
	use: {
		...rootConfig.use,
		...(Object.keys(previewHeaders).length > 0
			? { extraHTTPHeaders: { ...(configuredHeaders ?? {}), ...previewHeaders } }
			: {})
	},
	rootDir: webRoot,
	testDir: liveConfigDir,
	projects: [
		{ name: 'live-chromium', use: { viewport: { width: 1280, height: 800 } } }
	]
};
