<script lang="ts">
	import { onMount } from 'svelte';
	import {
		ApiClientError,
		fetchHealth,
		fetchReadiness,
		loginStaff,
		logoutStaff
	} from '#lib/api/client.ts';
	import ConfirmModal from '#lib/components/ConfirmModal.svelte';
	import StatusState from '#lib/components/StatusState.svelte';
	import { SYNTHETIC_SESSIONS, formatOwnerLabel } from '#lib/preview/synthetic.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import type { HealthPayload } from '#lib/types.ts';

	let email = $state('');
	let password = $state('');
	let tenantSlug = $state('');
	let deviceToken = $state('');
	let loggingIn = $state(false);
	let showLogoutModal = $state(false);
	let loginMessage = $state<string | null>(null);
	let loginError = $state<string | null>(null);

	let checkingHealth = $state(false);
	let healthData = $state<HealthPayload | null>(null);
	let readinessData = $state<HealthPayload | null>(null);

	async function runHealthCheck() {
		checkingHealth = true;
		const [healthRes, readyRes] = await Promise.allSettled([fetchHealth(), fetchReadiness()]);
		if (healthRes.status === 'fulfilled') {
			healthData = healthRes.value.data;
		} else {
			healthData = { status: 'unreachable', database: 'unknown', error: 'Proxy unreachable' };
		}
		if (readyRes.status === 'fulfilled') {
			readinessData = readyRes.value.data;
		} else {
			readinessData = { status: 'not_ready', database: 'unavailable', error: 'Readiness unreachable' };
		}
		checkingHealth = false;
	}

	async function handleLogin(e: SubmitEvent) {
		e.preventDefault();
		loginMessage = null;
		loginError = null;
		if (!tenantSlug.trim() || !email.trim() || !password || !deviceToken) {
			loginError = 'Tenant, staff email, password, and enrolled device token are required.';
			return;
		}
		loggingIn = true;
		try {
			const res = await loginStaff(tenantSlug.trim(), email.trim(), password, deviceToken);
			password = '';
			deviceToken = '';
			const rawRole = typeof res.role === 'string' ? res.role : null;
			const role =
				rawRole === 'counsellor' || rawRole === 'team_lead' || rawRole === 'manager'
					? rawRole
					: null;
			workspaceUi.setSessionAuthenticated(role, 'Authenticated on enrolled device & network.');
			loginMessage = 'Staff session established via secure cookie.';
		} catch (err) {
			password = '';
			deviceToken = '';
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
			loginError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Staff authentication endpoint pending Phase 3 backend implementation.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to reach /api/auth/login.';
		} finally {
			loggingIn = false;
		}
	}

	async function handleLogout() {
		loginMessage = null;
		loginError = null;
		try {
			await logoutStaff();
			workspaceUi.clearSession('unauthenticated', 'Signed out cleanly.');
			loginMessage = 'Signed out cleanly on server.';
		} catch (err) {
			if (err instanceof ApiClientError) {
				if (err.status === 401) {
					workspaceUi.clearSession('unauthenticated', err.message);
					loginError = `HTTP 401: ${err.message}`;
				} else {
					loginError =
						err.status === 404 || err.status === 501
							? 'Server sign-out endpoint pending Phase 3 contract/backend implementation (session state unchanged).'
							: `Sign-out failed (HTTP ${err.status}): ${err.message}`;
				}
			} else {
				loginError = 'Unable to reach /api/auth/logout; server session may remain active.';
			}
		}
	}

	onMount(() => {
		runHealthCheck();
	});
</script>

<div class="access-grid">
	<section class="card" aria-labelledby="login-heading">
		<h2 id="login-heading">Staff Sign-In &amp; Device Gate</h2>
		<p class="muted caption">
			Staff routes require an authenticated account membership, an enrolled office device token, and
			approved source network.
		</p>

		<form class="login-form" onsubmit={handleLogin}>
			<div class="field">
				<label for="tenant-slug">Tenant</label>
				<input id="tenant-slug" bind:value={tenantSlug} placeholder="your-tenant-slug" disabled={loggingIn} />
			</div>
			<div class="field">
				<label for="staff-email">Staff Email</label>
				<input
					id="staff-email"
					type="email"
					bind:value={email}
					placeholder="counsellor.n1@demo.example.org"
					disabled={loggingIn}
				/>
			</div>
			<div class="field">
				<label for="device-token">Enrolled Device Token</label>
				<input id="device-token" type="password" bind:value={deviceToken} autocomplete="off" disabled={loggingIn} />
			</div>
			<div class="field">
				<label for="staff-password">Password</label>
				<input
					id="staff-password"
					type="password"
					bind:value={password}
					autocomplete="current-password"
					disabled={loggingIn}
				/>
			</div>
			<div class="login-actions">
				<button type="submit" class="btn btn-primary" disabled={loggingIn}>
					{loggingIn ? 'Signing in...' : 'Sign In'}
				</button>
				{#if workspaceUi.sessionStatus === 'authenticated'}
					<button type="button" class="btn btn-secondary" onclick={() => (showLogoutModal = true)}>
						Sign Out
					</button>
				{/if}
			</div>
		</form>

		{#if workspaceUi.sessionStatus === 'expired' || workspaceUi.sessionStatus === 'revoked'}
			<div class="feedback">
				<StatusState
					kind="denied"
					title={workspaceUi.sessionStatus === 'expired'
						? 'Session Expired'
						: 'Device or Network Denied'}
					message={workspaceUi.sessionNotice ??
						'Server rejected access. Verify enrolled device certificate and office network.'}
				/>
			</div>
		{/if}
		{#if loginMessage}
			<p class="alert alert-ok feedback" role="status">{loginMessage}</p>
		{/if}
		{#if loginError}
			<p class="alert alert-warn feedback" role="alert">{loginError}</p>
		{/if}
		<p class="muted safeguard-inline">
			Sessions use server-issued HttpOnly cookies and CSRF headers. No secrets or raw contacts are
			stored in browser storage.
		</p>
	</section>

	<section class="card" aria-labelledby="health-heading">
		<div class="head-row">
			<div>
				<h2 id="health-heading">API Health &amp; UI Usability Metrics</h2>
				<p class="muted caption">Checks `/api/health` and tracks in-session task timing/errors.</p>
			</div>
			<button type="button" class="btn btn-secondary" onclick={runHealthCheck} disabled={checkingHealth}>
				{checkingHealth ? 'Checking...' : 'Check Health'}
			</button>
		</div>

		{#if healthData}
			<dl class="health-grid">
				<div>
					<dt>API Health</dt>
					<dd>{healthData.status ?? 'unreachable'}</dd>
				</div>
				<div>
					<dt>Readiness (/ready)</dt>
					<dd>{readinessData?.status ?? 'not_ready'} ({readinessData?.database ?? 'unknown'})</dd>
				</div>
				<div>
					<dt>Database (/health)</dt>
					<dd>{healthData.database ?? 'unknown'}</dd>
				</div>
				<div>
					<dt>Service &amp; Version</dt>
					<dd>{healthData.service ?? 'pragya-api'} {healthData.version ?? '—'}</dd>
				</div>
			</dl>
		{/if}

		<div class="metrics-box">
			<h3>In-Session Usability Measurements</h3>
			<p class="muted caption">
				Client-memory only (cleared on reload); measures task completion time and validation errors
				per UI_UX.md.
			</p>
			<dl class="health-grid">
				<div>
					<dt>Last Lead Capture</dt>
					<dd>
						{workspaceUi.metrics.leadCaptureDurationMs !== null
							? `${(workspaceUi.metrics.leadCaptureDurationMs / 1000).toFixed(1)}s`
							: 'Not measured'}
					</dd>
				</div>
				<div>
					<dt>Lead Capture Errors</dt>
					<dd>{workspaceUi.metrics.leadCaptureErrors}</dd>
				</div>
				<div>
					<dt>Last Follow-up Task</dt>
					<dd>
						{workspaceUi.metrics.followUpDurationMs !== null
							? `${(workspaceUi.metrics.followUpDurationMs / 1000).toFixed(1)}s`
							: 'Not measured'}
					</dd>
				</div>
				<div>
					<dt>Follow-up Errors</dt>
					<dd>{workspaceUi.metrics.followUpErrors}</dd>
				</div>
			</dl>
		</div>
	</section>

	{#if workspaceUi.previewMode}
		<section class="card preview-sessions-card" aria-labelledby="preview-sessions-heading">
			<div class="head-row">
				<div>
					<h2 id="preview-sessions-heading">Simulated Sessions &amp; Device Compliance</h2>
					<p class="muted caption">
						Preview fixture summary from `demo_master.json`: {workspaceUi.previewDashboardMetrics.approved_devices}
						of {workspaceUi.previewDashboardMetrics.total_devices} devices approved ({(
							workspaceUi.previewDashboardMetrics.device_compliance * 100
						).toFixed(1)}%).
					</p>
				</div>
				<span class="badge badge-warn">Simulated Preview Only</span>
			</div>
			<div class="session-table-wrap">
				<table class="session-table">
					<thead>
						<tr>
							<th>Session</th>
							<th>Staff</th>
							<th>Device</th>
							<th>Masked IP</th>
							<th>Outcome</th>
						</tr>
					</thead>
					<tbody>
						{#each SYNTHETIC_SESSIONS.slice(0, 8) as s (s.id)}
							<tr>
								<td class="mono">{s.id}</td>
								<td>{formatOwnerLabel(s.user_id)}</td>
								<td class="mono">{s.device_id}</td>
								<td class="mono">{s.ip_masked}</td>
								<td>
									<span class={['badge', s.outcome === 'authorized' ? 'badge-ok' : 'badge-err']}>
										{s.outcome}
									</span>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</section>
	{/if}
</div>

<ConfirmModal
	open={showLogoutModal}
	title="End Staff Session?"
	message="Signing out invalidates your server session cookie on the enrolled office device."
	confirmLabel="Sign Out"
	onCancel={() => (showLogoutModal = false)}
	onConfirm={() => {
		showLogoutModal = false;
		handleLogout();
	}}
/>

<style>
	.access-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 1.25rem;
		align-items: start;
	}

	@media (max-width: 900px) {
		.access-grid {
			grid-template-columns: 1fr;
		}
	}

	h2 {
		margin: 0;
		font-size: 1.1rem;
	}

	h3 {
		margin: 0;
		font-size: 0.95rem;
	}

	.caption {
		margin: 0.25rem 0 0;
		font-size: 0.84rem;
	}

	.login-form {
		margin-top: 1rem;
		display: flex;
		flex-direction: column;
		gap: 0.85rem;
	}

	.feedback {
		margin: 0.85rem 0 0;
	}

	.login-actions {
		display: flex;
		gap: 0.65rem;
		flex-wrap: wrap;
	}

	.safeguard-inline {
		margin: 0.85rem 0 0;
		font-size: 0.78rem;
	}

	.head-row {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 0.75rem;
	}

	.health-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.75rem;
		margin: 0.9rem 0 0;
		padding-top: 0.85rem;
		border-top: 1px solid var(--border);
	}

	dt {
		font-size: 0.72rem;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--text-muted);
	}

	dd {
		margin: 0.2rem 0 0;
		font-weight: 600;
		font-size: 0.9rem;
	}

	.metrics-box {
		margin-top: 1.15rem;
		padding-top: 1rem;
		border-top: 1px solid var(--border);
	}

	.preview-sessions-card {
		grid-column: 1 / -1;
	}

	.session-table-wrap {
		margin-top: 0.9rem;
		overflow-x: auto;
		border: 1px solid var(--border);
		border-radius: 12px;
	}

	.session-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 13px;
	}

	.session-table th,
	.session-table td {
		text-align: left;
		padding: 0.6rem 0.75rem;
		border-bottom: 1px solid var(--border);
	}

	.session-table th {
		background: var(--bg);
		font-size: 12px;
		color: var(--muted);
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
	}
</style>
