<script lang="ts">
	import { onMount } from 'svelte';
	import { ApiClientError, fetchHealth, loginStaff } from '$lib/api/client';
	import { workspaceUi } from '$lib/stores/workspace.svelte';
	import type { HealthPayload } from '$lib/types';

	let email = $state('');
	let password = $state('');
	let loggingIn = $state(false);
	let loginMessage = $state<string | null>(null);
	let loginError = $state<string | null>(null);

	let checkingHealth = $state(false);
	let healthData = $state<HealthPayload | null>(null);

	async function runHealthCheck() {
		checkingHealth = true;
		try {
			const res = await fetchHealth();
			healthData = res.data;
		} catch {
			healthData = { status: 'unreachable', database: 'unknown', error: 'Proxy unreachable' };
		} finally {
			checkingHealth = false;
		}
	}

	async function handleLogin(e: SubmitEvent) {
		e.preventDefault();
		loginMessage = null;
		loginError = null;
		if (!email.trim() || !password) {
			loginError = 'Staff email and password are required.';
			return;
		}
		loggingIn = true;
		try {
			await loginStaff(email.trim(), password);
			password = '';
			loginMessage = 'Staff session established.';
		} catch (err) {
			password = '';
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

	onMount(() => {
		runHealthCheck();
	});
</script>

<div class="access-grid">
	<section class="card" aria-labelledby="login-heading">
		<h2 id="login-heading">Staff Sign-In &amp; Device Gate</h2>
		<p class="muted caption">
			Staff routes require an authenticated session, enrolled office device certificate (mTLS), and
			approved source network.
		</p>

		<form class="login-form" onsubmit={handleLogin}>
			<div class="field">
				<label for="staff-email">Staff Email</label>
				<input
					id="staff-email"
					type="email"
					bind:value={email}
					placeholder="counsellor.n1@nova-demo.example.org"
					disabled={loggingIn}
				/>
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
			<button type="submit" class="btn btn-primary" disabled={loggingIn}>
				{loggingIn ? 'Signing in...' : 'Sign In'}
			</button>
		</form>

		{#if loginMessage}
			<p class="alert alert-ok feedback" role="status">{loginMessage}</p>
		{/if}
		{#if loginError}
			<p class="alert alert-warn feedback" role="alert">{loginError}</p>
		{/if}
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
					<dt>API Status</dt>
					<dd>{healthData.status ?? 'unreachable'}</dd>
				</div>
				<div>
					<dt>Database</dt>
					<dd>{healthData.database ?? 'unknown'}</dd>
				</div>
				<div>
					<dt>Service</dt>
					<dd>{healthData.service ?? 'pragya-api'}</dd>
				</div>
				<div>
					<dt>Version</dt>
					<dd>{healthData.version ?? '—'}</dd>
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
</div>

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
</style>
