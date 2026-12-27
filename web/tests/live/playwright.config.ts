import path from 'node:path';
import { fileURLToPath } from 'node:url';
import rootConfig from '../../playwright.config';

const liveConfigDir = path.dirname(fileURLToPath(import.meta.url));
const webRoot = path.resolve(liveConfigDir, '../..');

export default {
	...rootConfig,
	rootDir: webRoot,
	testDir: liveConfigDir,
	projects: [
		{ name: 'live-chromium', use: { viewport: { width: 1280, height: 800 } } }
	]
};
