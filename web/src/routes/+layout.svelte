<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import '../app.css';
	import { page } from '$app/state';
	import { ApiClientError, fetchCurrentSession } from '#lib/api/client.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';

	let { children } = $props();

	let mobileNavOpen = $state(false);
	let notificationsOpen = $state(false);
	let protectedRoute = $derived(
		['/dashboard', '/leads', '/pipeline', '/tasks', '/communications', '/team', '/analytics', '/risk', '/audit', '/settings', '/team-lead', '/manager', '/access'].includes(page.url.pathname) || page.url.pathname.startsWith('/leads/')
	);
	let roleAllowed = $derived(
		(!['/analytics', '/risk', '/audit', '/manager'].includes(page.url.pathname) || workspaceUi.sessionRole === 'manager') &&
		(!['/team', '/team-lead'].includes(page.url.pathname) || workspaceUi.sessionRole === 'manager' || workspaceUi.sessionRole === 'team_lead')
	);

	$effect(() => {
		if (protectedRoute &&
			workspaceUi.sessionStatus !== 'unknown' && workspaceUi.sessionStatus !== 'authenticated') {
			void goto('/login');
		}
	});

	onMount(() => {
		void (async () => {
			try {
				const session = await fetchCurrentSession();
				if (workspaceUi.sessionStatus !== 'unknown') return;
				if (session.authenticated === true) {
					workspaceUi.setSessionAuthenticated(session.role, 'Verified server session.');
				} else {
					workspaceUi.clearSession('unauthenticated');
				}
			} catch (err) {
				if (workspaceUi.sessionStatus !== 'unknown') return;
				if (err instanceof ApiClientError) {
					if (err.status === 401) workspaceUi.clearSession('unauthenticated');
					else if (err.status === 403) workspaceUi.applyHttpDenial(err.status, err.code, err.message);
					else workspaceUi.clearSession('unauthenticated', 'Session check unavailable. Try signing in again.');
				} else {
					workspaceUi.clearSession('unauthenticated', 'Session check unavailable. Try signing in again.');
				}
			}
		})();
	});

	const routeTitles: Record<string, string> = {
		'/dashboard': 'Dashboard',
		'/leads': 'Leads',
		'/pipeline': 'Pipeline',
		'/tasks': 'Follow-up tasks',
		'/communications': 'Communications',
		'/team': 'Team queue',
		'/analytics': 'Analytics',
		'/risk': 'Advisory risk',
		'/audit': 'Audit activity',
		'/settings': 'Settings & access',
		'/team-lead': 'Team queue',
		'/manager': 'Manager overview',
		'/intake': 'Public Lead Intake',
		'/access': 'Settings & access',
		'/login': 'Staff sign in'
	};

	let currentTitle = $derived(routeTitles[page.url.pathname] ?? (page.url.pathname.startsWith('/leads/') ? 'Lead details' : 'Admissions workspace'));

	let realNotices = $derived.by(() => {
		const list: string[] = [];
		if (workspaceUi.sessionStatus === 'expired') {
			list.push(workspaceUi.sessionNotice ?? 'Staff session expired. Sign in again.');
		} else if (workspaceUi.sessionStatus === 'revoked' || workspaceUi.sessionStatus === 'denied') {
			list.push(workspaceUi.sessionNotice ?? 'Device certificate or office network denied.');
		}
		return list;
	});

	const sidebarLinks = [
		{ href: '/dashboard', path: '/dashboard', label: 'Dashboard', icon: 'dashboard' },
		{ href: '/leads', path: '/leads', label: 'Leads', icon: 'leads' },
		{ href: '/pipeline', path: '/pipeline', label: 'Pipeline', icon: 'pipeline' },
		{ href: '/tasks', path: '/tasks', label: 'Tasks', icon: 'tasks' },
		{ href: '/communications', path: '/communications', label: 'Communications', icon: 'comms' },
		{ href: '/team', path: '/team', label: 'Team', icon: 'team' },
		{ href: '/analytics', path: '/analytics', label: 'Analytics', icon: 'reports' },
		{ href: '/risk', path: '/risk', label: 'AI risk', icon: 'reports' },
		{ href: '/audit', path: '/audit', label: 'Audit', icon: 'leads' },
		{ href: '/settings', path: '/settings', label: 'Settings', icon: 'settings' }
	];
	const navIconPaths: Record<string, string> = {
		dashboard: 'M3 3h6v6H3zM11 3h6v6h-6zM3 11h6v6H3zM11 11h6v6h-6z',
		leads: 'M4 4h12v12H4zM7 8h6M7 11h6M7 14h4',
		pipeline: 'M3 4h4v12H3zM8 4h4v12H8zM13 4h4v12h-4z',
		tasks: 'M4 4h12v12H4zM7 9l1.5 1.5L11 8M7 14h6',
		comms: 'M3 4h14v10H8l-4 3v-3H3zM6 8h8M6 11h5',
		team: 'M7 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 17v-2a5 5 0 0 1 10 0v2zM14 9a2.5 2.5 0 1 0 0-5M14 12a4 4 0 0 1 4 4v1',
		reports: 'M3 17h14M5 14V9M9 14V5M13 14v-3M17 14V7',
		settings: 'M10 3v2M10 15v2M3 10h2M15 10h2M5 5l1.5 1.5M13.5 13.5L15 15M15 5l-1.5 1.5M6.5 13.5L5 15M10 13a3 3 0 1 0 0-6 3 3 0 0 0 0 6z'
	};
	let visibleLinks = $derived(sidebarLinks.filter((item) => {
		if (workspaceUi.sessionStatus !== 'authenticated') return false;
		if (item.path === '/team') return workspaceUi.sessionRole === 'team_lead' || workspaceUi.sessionRole === 'manager';
		if (['/analytics', '/risk', '/audit'].includes(item.path)) return workspaceUi.sessionRole === 'manager';
		return true;
	}));

	function isLinkActive(item: (typeof sidebarLinks)[number]): boolean {
		return item.path === page.url.pathname || (item.path === '/leads' && page.url.pathname.startsWith('/leads/'));
	}
</script>

<a class="skip-link" href="#main-workspace">Skip to workspace content</a>

{#if page.url.pathname === '/login'}
	<main id="main-workspace" class="login-shell">{@render children()}</main>
{:else}
<div class={['workspace-frame', workspaceUi.sidebarCollapsed && 'sidebar-is-collapsed']}>
	<aside class={['sidebar', mobileNavOpen && 'mobile-open']} aria-label="Primary sidebar">
		<div class="sidebar-top">
			<a href="/" class="brand-lockup" onclick={() => (mobileNavOpen = false)}>
				<span class="brand-logo" aria-hidden="true">P</span>
				{#if !workspaceUi.sidebarCollapsed}
					<div class="brand-copy">
						<strong>PRAGYA</strong>
						<span>Admissions Workspace</span>
					</div>
				{/if}
			</a>
			<button
				type="button"
				class="collapse-btn"
				aria-label={workspaceUi.sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
				onclick={() => workspaceUi.sidebarCollapsed = !workspaceUi.sidebarCollapsed}
			>
				<svg width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
					<path
						d={workspaceUi.sidebarCollapsed ? 'M6 3L11 8L6 13' : 'M10 3L5 8L10 13'}
						stroke="currentColor"
						stroke-width="1.6"
						stroke-linecap="round"
						stroke-linejoin="round"
					/>
				</svg>
			</button>
		</div>

		<nav aria-label="Workspace navigation" class="sidebar-nav">
			{#each visibleLinks as item}
				<a
					href={item.href}
					class={['side-link', isLinkActive(item) && 'active']}
					aria-current={isLinkActive(item) ? 'page' : undefined}
					onclick={() => (mobileNavOpen = false)}
				>
					<svg class="side-icon" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={navIconPaths[item.icon]} /></svg>
					{#if !workspaceUi.sidebarCollapsed}
						<span class="side-label">{item.label}</span>
					{:else}
						<span class="sr-only">{item.label}</span>
					{/if}
				</a>
			{/each}
		</nav>

		<div class="sidebar-footer">
			<div class="user-card">
				<span class="avatar-dot" aria-hidden="true">
					{workspaceUi.sessionRole ? workspaceUi.sessionRole[0].toUpperCase() : 'G'}
				</span>
				{#if !workspaceUi.sidebarCollapsed}
					<div class="user-meta">
						<strong>
							{#if workspaceUi.sessionStatus === 'authenticated'}
								{workspaceUi.sessionRole ?? 'Staff'} Session
							{:else}
								Session Unverified
							{/if}
						</strong>
						<span>
							{#if workspaceUi.sessionStatus === 'authenticated'}
								Enrolled device &amp; network
							{:else if workspaceUi.sessionStatus === 'expired'}
								Session expired
							{:else if workspaceUi.sessionStatus === 'revoked'}
								Device/network denied
							{:else}
								Deny-by-default boundary
							{/if}
						</span>
					</div>
				{/if}
			</div>
		</div>
	</aside>

	<div class="content-column">
		<header class="topbar">
			<div class="topbar-inner">
				<div class="topbar-left">
					<button
						type="button"
						class="mobile-menu-btn"
						aria-label="Toggle navigation drawer"
						aria-expanded={mobileNavOpen}
						onclick={() => (mobileNavOpen = !mobileNavOpen)}
					>
						<svg width="18" height="18" viewBox="0 0 18 18" fill="none" aria-hidden="true">
							<path
								d="M2.5 5H15.5M2.5 9H15.5M2.5 13H15.5"
								stroke="currentColor"
								stroke-width="1.6"
								stroke-linecap="round"
							/>
						</svg>
					</button>
					<span class="topbar-title">{currentTitle}</span>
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
				</div>

				<div class="topbar-right">
					{#if workspaceUi.sessionStatus !== 'authenticated'}
						<a href="/login" class="btn btn-primary">Sign in</a>
					{/if}
					{#if workspaceUi.sessionStatus === 'authenticated'}
					<div class="topbar-search">
						<input
							id="global-topbar-search"
							type="search"
							aria-label="Quick filter loaded leads"
							placeholder="Filter leads..."
							bind:value={workspaceUi.quickSearch}
						/>
					</div>
					{/if}

					<div class="notif-wrap">
						<button
							type="button"
							class="btn btn-secondary notif-btn"
							aria-label="Workspace notifications"
							aria-expanded={notificationsOpen}
							onclick={() => (notificationsOpen = !notificationsOpen)}
						>
							Notices
							{#if realNotices.length > 0}
								<span class="badge badge-warn">{realNotices.length}</span>
							{/if}
						</button>
						{#if notificationsOpen}
							<div class="notif-popover" role="region" aria-label="Workspace notices">
								<strong>System &amp; Security Notices</strong>
								{#if realNotices.length === 0}
									<p class="small-muted">No active alerts or session warnings.</p>
								{:else}
									<ul>
										{#each realNotices as n}
											<li>{n}</li>
										{/each}
									</ul>
								{/if}
							</div>
						{/if}
					</div>

					{#if workspaceUi.sessionStatus === 'authenticated'}
					<a
						href="/intake"
						class="btn btn-primary cta-link"
						aria-current={page.url.pathname === '/intake' ? 'page' : undefined}
					>
						+ New Lead
					</a>
					{/if}
				</div>
			</div>
		</header>

		{#if workspaceUi.sessionStatus === 'expired' || workspaceUi.sessionStatus === 'revoked'}
			<div class="session-banner" role="alert">
				<strong>
					{workspaceUi.sessionStatus === 'expired'
						? 'Staff session expired:'
						: 'Access restricted by device or network policy:'}
				</strong>
				{workspaceUi.sessionNotice ?? 'Re-authenticate on an enrolled office device.'}
						<a href="/login" class="banner-link">Go to sign in</a>
			</div>
		{/if}

		{#if workspaceUi.toasts.length > 0}
			<div class="toast-stack" aria-live="polite">
				{#each workspaceUi.toasts as toast (toast.id)}
					<div class={['toast-item', `toast-${toast.kind}`]} role="status">
						<span>{toast.message}</span>
						<button
							type="button"
							class="toast-close"
							aria-label="Dismiss notification"
							onclick={() => workspaceUi.dismissToast(toast.id)}
						>
							×
						</button>
					</div>
				{/each}
			</div>
		{/if}

		<main id="main-workspace" class="main-content">
			{#if protectedRoute && workspaceUi.sessionStatus !== 'authenticated'}
				<div role="status" class="route-check">Checking staff access…</div>
			{:else if protectedRoute && !roleAllowed}
				<div role="alert" class="route-check">Your staff role does not have access to this module. <a href="/dashboard">Return to dashboard</a>.</div>
			{:else}
				{@render children()}
			{/if}
		</main>
	</div>
</div>

<nav class="mobile-bottom-nav" aria-label="Mobile workspace navigation">
	<a href="/dashboard" class={['mnav-link', page.url.pathname === '/dashboard' && 'active']} aria-current={page.url.pathname === '/dashboard' ? 'page' : undefined}>Dashboard</a>
	<a href="/leads" class={['mnav-link', page.url.pathname === '/leads' && 'active']} aria-current={page.url.pathname === '/leads' ? 'page' : undefined}>Leads</a>
	{#if workspaceUi.sessionRole === 'team_lead' || workspaceUi.sessionRole === 'manager'}
	<a href="/team" class={['mnav-link', page.url.pathname === '/team' && 'active']} aria-current={page.url.pathname === '/team' ? 'page' : undefined}>Team</a>
	{/if}
	{#if workspaceUi.sessionRole === 'manager'}
	<a href="/analytics" class={['mnav-link', page.url.pathname === '/analytics' && 'active']} aria-current={page.url.pathname === '/analytics' ? 'page' : undefined}>Analytics</a>
	{/if}
	<a href="/intake" class={['mnav-link', page.url.pathname === '/intake' && 'active']} aria-current={page.url.pathname === '/intake' ? 'page' : undefined}>Intake</a>
	<a href="/settings" class={['mnav-link', page.url.pathname === '/settings' && 'active']} aria-current={page.url.pathname === '/settings' ? 'page' : undefined}>Settings</a>
</nav>
{/if}

<style>
	.login-shell { min-height: 100vh; }
	.route-check { padding: 2rem; color: var(--text-muted); }
	.skip-link {
		position: absolute;
		left: -9999px;
		top: 0;
		background: var(--primary);
		color: #ffffff;
		padding: 0.55rem 1rem;
		z-index: 300;
		font-weight: 600;
	}

	.skip-link:focus {
		left: 0.75rem;
		top: 0.75rem;
		border-radius: 10px;
	}

	.workspace-frame {
		min-height: 100vh;
		display: grid;
		grid-template-columns: 240px minmax(0, 1fr);
	}

	.workspace-frame.sidebar-is-collapsed {
		grid-template-columns: 72px minmax(0, 1fr);
	}

	.sidebar {
		background: var(--sidebar);
		color: var(--sidebar-text);
		display: flex;
		flex-direction: column;
		justify-content: flex-start;
		gap: 1rem;
		padding: 1rem 0.75rem;
		border-right: 1px solid var(--border);
		align-self: stretch;
		min-height: 100vh;
	}

	.sidebar-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		padding: 0 0.25rem 1rem;
		border-bottom: 1px solid var(--border);
	}

	.brand-lockup {
		display: flex;
		align-items: center;
		gap: 0.65rem;
		text-decoration: none;
		color: var(--text);
	}

	.brand-logo {
		width: 34px;
		height: 34px;
		border-radius: 10px;
		background: var(--primary);
		color: #FFFFFF;
		display: grid;
		place-items: center;
		font-weight: 700;
		font-size: 16px;
		flex-shrink: 0;
	}

	.brand-copy strong {
		display: block;
		font-size: 15px;
		letter-spacing: 0.02em;
		color: var(--text);
	}

	.brand-copy span {
		display: block;
		font-size: 11px;
		color: var(--text-muted);
	}

	.collapse-btn {
		width: 28px;
		height: 28px;
		border-radius: 8px;
		border: 1px solid var(--border);
		background: transparent;
		color: var(--sidebar-text);
		display: grid;
		place-items: center;
		cursor: pointer;
	}

	.collapse-btn:hover {
		background: var(--primary-soft);
		color: var(--primary-ink);
	}

	.sidebar-nav {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		margin-top: 0.5rem;
	}

	.side-link {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		padding: 0.58rem 0.72rem;
		border-radius: 10px;
		text-decoration: none;
		color: var(--sidebar-text);
		font-size: 13.5px;
		font-weight: 500;
		transition: color 0.12s ease;
	}

	.side-link:hover {
		background: var(--primary-soft);
		color: var(--primary-ink);
	}

	.side-link.active {
		background: var(--primary-soft);
		color: var(--primary-ink);
		font-weight: 600;
	}

	.side-icon { width: 17px; height: 17px; flex-shrink: 0; opacity: .84; }

	.side-label {
		flex: 1;
	}

	.sidebar-footer {
		padding-top: 0.85rem;
		border-top: 1px solid var(--border);
		margin-top: auto;
	}

	.user-card {
		display: flex;
		align-items: center;
		gap: 0.65rem;
		padding: 0.45rem;
		border-radius: 10px;
		background: var(--surface-subtle);
	}

	.avatar-dot {
		width: 32px;
		height: 32px;
		border-radius: 999px;
		background: var(--accent);
		color: #FFFFFF;
		display: grid;
		place-items: center;
		font-weight: 700;
		font-size: 13px;
		flex-shrink: 0;
	}

	.user-meta strong {
		display: block;
		font-size: 12.5px;
		color: var(--text);
	}

	.user-meta span {
		display: block;
		font-size: 11px;
		color: var(--text-muted);
	}

	.content-column {
		min-width: 0;
		display: flex;
		flex-direction: column;
	}

	.topbar {
		background: var(--card);
		border-bottom: 1px solid var(--border);
		z-index: 40;
	}

	.topbar-inner {
		max-width: 1440px;
		margin: 0 auto;
		padding: 0.65rem 1.5rem;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.85rem;
		flex-wrap: wrap;
	}

	.topbar-left {
		display: flex;
		align-items: center;
		gap: 0.65rem;
		flex-wrap: wrap;
	}

	.mobile-menu-btn {
		display: none;
		width: 40px;
		height: 40px;
		border-radius: 10px;
		border: 1px solid var(--border);
		background: var(--card);
		color: var(--text);
		place-items: center;
		cursor: pointer;
	}

	.topbar-title {
		font-weight: 600;
		font-size: 14px;
		color: var(--text);
	}

	.topbar-right {
		display: flex;
		align-items: center;
		gap: 0.55rem;
		flex-wrap: wrap;
	}

	.topbar-search input {
		height: 40px;
		width: 190px;
		padding: 0 0.75rem;
		border-radius: 10px;
		border: 1px solid var(--border);
		background: var(--bg);
		font: inherit;
		font-size: 13px;
		color: var(--text);
	}

	.topbar-search input:focus {
		outline: none;
		border-color: var(--primary);
		background: var(--card);
		box-shadow: 0 0 0 3px rgba(99, 102, 241, 0.2);
	}

	.notif-wrap {
		position: relative;
	}

	.notif-popover {
		position: absolute;
		right: 0;
		top: calc(100% + 6px);
		width: 280px;
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: 12px;
		box-shadow: var(--shadow-md);
		padding: 0.85rem;
		z-index: 60;
		font-size: 12.5px;
	}

	.notif-popover ul {
		margin: 0.5rem 0 0;
		padding-left: 1rem;
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
	}

	.session-banner {
		background: var(--err-soft);
		border-bottom: 1px solid #FECACA;
		color: var(--err);
		font-size: 13px;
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
		border-bottom: 1px solid #FDE68A;
		color: var(--warn);
		font-size: 13px;
		padding: 0.5rem 1.5rem;
		text-align: center;
	}

	.toast-stack {
		position: fixed;
		right: 1rem;
		bottom: 1rem;
		z-index: 150;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		max-width: 340px;
	}

	.toast-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.75rem 0.9rem;
		border-radius: 12px;
		border: 1px solid var(--border);
		background: var(--card);
		box-shadow: var(--shadow-md);
		font-size: 13px;
	}

	.toast-ok {
		border-color: #BBF7D0;
		background: var(--ok-soft);
		color: var(--ok);
	}

	.toast-warn {
		border-color: #FDE68A;
		background: var(--warn-soft);
		color: var(--warn);
	}

	.toast-err {
		border-color: #FECACA;
		background: var(--err-soft);
		color: var(--err);
	}

	.toast-close {
		border: 0;
		background: transparent;
		font-size: 16px;
		cursor: pointer;
		color: inherit;
	}

	.main-content {
		flex: 1;
		max-width: 1440px;
		width: 100%;
		margin: 0 auto;
		padding: 1.5rem;
	}

	.mobile-bottom-nav {
		display: none;
	}

	@media (max-width: 900px) {
		.workspace-frame,
		.workspace-frame.sidebar-is-collapsed {
			grid-template-columns: 1fr;
		}

		.sidebar {
			display: none;
		}

		.sidebar.mobile-open {
			display: flex;
			position: fixed;
			left: 0;
			top: 0;
			height: 100vh;
			overflow-y: auto;
			width: 240px;
			z-index: 180;
		}

		.collapse-btn {
			display: none;
		}

		.mobile-menu-btn {
			display: grid;
		}

		.topbar-search,
		.notif-wrap {
			display: none;
		}

		.topbar-inner {
			padding: 0.6rem 0.9rem;
		}

		.main-content {
			padding: 1rem 0.9rem 5.25rem;
		}

		.toast-stack {
			bottom: 4.75rem;
			right: 0.75rem;
			left: 0.75rem;
			max-width: none;
		}

		.mobile-bottom-nav {
			display: grid;
			grid-auto-columns: minmax(0, 1fr);
			grid-auto-flow: column;
			position: fixed;
			left: 0;
			right: 0;
			bottom: 0;
			background: var(--sidebar);
			border-top: 1px solid var(--border);
			padding: 0.35rem 0.25rem;
			z-index: 120;
		}

		.mnav-link {
			text-align: center;
			text-decoration: none;
			color: var(--sidebar-text);
			font-size: 11px;
			font-weight: 600;
			padding: 0.55rem 0.2rem;
			border-radius: 8px;
			white-space: nowrap;
			overflow: hidden;
			text-overflow: ellipsis;
		}

		.mnav-link.active {
			background: var(--primary-soft);
			color: var(--primary-ink);
		}
	}
</style>
