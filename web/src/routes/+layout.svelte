<script lang="ts">
	import '../app.css';
	import { page } from '$app/state';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';

	let { children } = $props();

	const navItems = [
		{ href: '/', label: 'Counsellor' },
		{ href: '/team-lead', label: 'Team Lead' },
		{ href: '/manager', label: 'Manager' },
		{ href: '/intake', label: 'Lead Intake' },
		{ href: '/access', label: 'Access & Health' }
	];
</script>

<a class="skip-link" href="#main-workspace">Skip to workspace content</a>

<div class="app-shell">
	<header class="topbar">
		<div class="topbar-inner">
			<div class="brand">
				<span class="brand-mark" aria-hidden="true">P</span>
				<div>
					<strong>PRAGYA CRM</strong>
					<span class="subtitle">Privacy-First Admissions Workspace</span>
				</div>
			</div>

			<nav aria-label="Workspace navigation" class="main-nav">
				{#each navItems as item}
					<a
						href={item.href}
						class={['nav-link', page.url.pathname === item.href && 'active']}
						aria-current={page.url.pathname === item.href ? 'page' : undefined}
					>
						{item.label}
					</a>
				{/each}
			</nav>

			<div class="mode-controls">
				<span
					class={[
						'badge',
						workspaceUi.sessionStatus === 'authenticated'
							? 'badge-ok'
							: workspaceUi.sessionStatus === 'expired' ||
								  workspaceUi.sessionStatus === 'revoked' ||
								  workspaceUi.sessionStatus === 'denied'
								? 'badge-err'
								: ''
					]}
				>
					{#if workspaceUi.sessionStatus === 'authenticated'}
						Session Active{workspaceUi.sessionRole ? ` (${workspaceUi.sessionRole})` : ''}
					{:else if workspaceUi.sessionStatus === 'expired'}
						Session Expired
					{:else if workspaceUi.sessionStatus === 'revoked'}
						Device/Network Denied
					{:else if workspaceUi.sessionStatus === 'denied'}
						Access Denied
					{:else}
						Session Unverified
					{/if}
				</span>

				<button
					type="button"
					class={['btn', workspaceUi.previewMode ? 'btn-primary' : 'btn-secondary']}
					aria-pressed={workspaceUi.previewMode}
					onclick={() => workspaceUi.setPreviewMode(!workspaceUi.previewMode)}
				>
					{workspaceUi.previewMode ? 'UI Preview: On' : 'UI Preview: Off'}
				</button>
			</div>
		</div>
	</header>

	{#if !workspaceUi.previewMode && (workspaceUi.sessionStatus === 'expired' || workspaceUi.sessionStatus === 'revoked')}
		<div class="session-banner" role="alert">
			<strong>
				{workspaceUi.sessionStatus === 'expired'
					? 'Staff session expired:'
					: 'Access restricted by device or network policy:'}
			</strong>
			{workspaceUi.sessionNotice ?? 'Re-authenticate on an enrolled office device.'}
			<a href="/access" class="banner-link">Go to Access &amp; Sign-In</a>
		</div>
	{/if}

	{#if workspaceUi.previewMode}
		<div class="preview-banner" role="status">
			<strong>Client-Only Synthetic Preview Active:</strong> Displaying masked synthetic fixtures in
			memory (no live backend server or database persistence). Toggle off to query live `/api/*`
			routes.
		</div>
	{/if}

	<main id="main-workspace" class="main-content">
		{@render children()}
	</main>
</div>

<style>
	.skip-link {
		position: absolute;
		left: -9999px;
		top: 0;
		background: var(--accent);
		color: #ffffff;
		padding: 0.5rem 0.9rem;
		z-index: 100;
		font-weight: 600;
	}

	.skip-link:focus {
		left: 0.75rem;
		top: 0.75rem;
		border-radius: 6px;
	}

	.app-shell {
		min-height: 100vh;
		display: flex;
		flex-direction: column;
	}

	.topbar {
		background: var(--surface);
		border-bottom: 1px solid var(--border);
	}

	.topbar-inner {
		max-width: 1260px;
		margin: 0 auto;
		padding: 0.75rem 1.5rem;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		flex-wrap: wrap;
	}

	.brand {
		display: flex;
		align-items: center;
		gap: 0.7rem;
	}

	.brand-mark {
		width: 2.1rem;
		height: 2.1rem;
		border-radius: 7px;
		background: var(--accent);
		color: #ffffff;
		display: grid;
		place-items: center;
		font-weight: 700;
	}

	.subtitle {
		display: block;
		font-size: 0.78rem;
		color: var(--text-muted);
	}

	.main-nav {
		display: flex;
		align-items: center;
		gap: 0.35rem;
		flex-wrap: wrap;
	}

	.nav-link {
		text-decoration: none;
		color: var(--text-muted);
		font-size: 0.875rem;
		font-weight: 600;
		padding: 0.42rem 0.75rem;
		border-radius: 7px;
		border: 1px solid transparent;
	}

	.nav-link:hover {
		background: var(--surface-subtle);
		color: var(--text);
	}

	.nav-link.active {
		background: var(--accent-soft);
		color: var(--accent);
		border-color: #bfdbfe;
	}

	.mode-controls {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		flex-wrap: wrap;
	}

	.session-banner {
		background: var(--err-soft);
		border-bottom: 1px solid #fecaca;
		color: var(--err);
		font-size: 0.84rem;
		padding: 0.55rem 1.5rem;
		text-align: center;
	}

	.banner-link {
		margin-left: 0.5rem;
		font-weight: 600;
		color: inherit;
	}

	.preview-banner {
		background: var(--warn-soft);
		border-bottom: 1px solid #fde68a;
		color: var(--warn);
		font-size: 0.84rem;
		padding: 0.5rem 1.5rem;
		text-align: center;
	}

	.main-content {
		flex: 1;
		max-width: 1260px;
		width: 100%;
		margin: 0 auto;
		padding: 1.5rem;
	}
</style>
