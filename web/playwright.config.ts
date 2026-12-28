// Playwright configuration for PRAGYA CRM UI & E2E verification.
const procEnv = (globalThis as { process?: { env?: Record<string, string | undefined> } }).process
	?.env;
const port = Number(procEnv?.PRAGYA_E2E_PORT ?? '4175');
const webUrl = procEnv?.PRAGYA_WEB_URL ?? `http://127.0.0.1:${port}`;

export default {
	testDir: './tests/e2e',
	reporter: 'list',
	timeout: 30_000,
	use: {
		baseURL: webUrl,
		trace: 'on-first-retry',
		launchOptions: {
			...(procEnv?.PRAGYA_BROWSER_EXECUTABLE
				? { executablePath: procEnv.PRAGYA_BROWSER_EXECUTABLE }
				: {}),
			args: ['--no-proxy-server']
		}
	},
	...(procEnv?.PRAGYA_E2E_EXTERNAL === '1'
		? {}
		: {
				webServer: {
					command: 'node build/index.js',
					port,
					reuseExistingServer: false,
					env: {
						HOST: '127.0.0.1',
						PORT: String(port),
						ORIGIN: webUrl,
						API_INTERNAL_URL: 'http://127.0.0.1:18080'
					}
				}
			}),
	projects: [
		{ name: 'desktop-chromium', use: { viewport: { width: 1280, height: 800 } } },
		{ name: 'mobile-chromium', use: { viewport: { width: 390, height: 844 } } }
	]
};
