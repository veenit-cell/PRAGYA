// Live ingress Playwright configuration (P0-007-UI / P0-017-UI).
// Invoke with: PRAGYA_WEB_URL=https://localhost:8443 npx playwright test --config=playwright.live.config.ts
const procEnv = (globalThis as { process?: { env?: Record<string, string | undefined> } }).process
	?.env;
const liveUrl = procEnv?.PRAGYA_WEB_URL ?? 'http://127.0.0.1:4175';

export default {
	testDir: './tests/live',
	reporter: 'list',
	timeout: 30_000,
	use: {
		baseURL: liveUrl,
		ignoreHTTPSErrors: true,
		trace: 'on-first-retry',
		launchOptions: {
			args: ['--no-proxy-server']
		}
	},
	projects: [{ name: 'live-desktop-chromium', use: { viewport: { width: 1280, height: 800 } } }]
};
