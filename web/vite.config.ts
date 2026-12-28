import adapterNode from '@sveltejs/adapter-node';
import adapterVercel from '@sveltejs/adapter-vercel';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

const isVercel = Boolean(
	(globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env?.VERCEL
);

export default defineConfig({
	plugins: [
		sveltekit({
			adapter: isVercel ? adapterVercel() : adapterNode()
		})
	],
	server: {
		port: 3000
	}
});
