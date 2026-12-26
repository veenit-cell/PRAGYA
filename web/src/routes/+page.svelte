<script lang="ts">
	interface HealthPayload {
		status?: string;
		service?: string;
		version?: string;
		database?: string;
		timestamp_utc?: string;
		error?: string;
	}

	let healthState = $state<'idle' | 'loading' | 'ok' | 'error'>('idle');
	let healthData = $state<HealthPayload | null>(null);

	async function checkApiHealth() {
		healthState = 'loading';
		try {
			const res = await fetch('/api/health');
			const body = (await res.json()) as HealthPayload;
			healthData = body;
			healthState = res.ok ? 'ok' : 'error';
		} catch {
			healthData = { error: 'API server unreachable from SvelteKit proxy' };
			healthState = 'error';
		}
	}
</script>

<section aria-labelledby="workspace-heading" class="workspace-intro">
	<h1 id="workspace-heading">Admissions Workspace</h1>
	<p class="lead-copy">
		Privacy-first admissions workspace for NOVA 2026. Contact identifiers remain masked in staff
		views and resolved only inside the communication gateway.
	</p>
</section>

<section aria-labelledby="health-heading" class="card health-card">
	<div class="card-header">
		<div>
			<h2 id="health-heading">System Connectivity (Phase 1)</h2>
			<p class="muted">Checks the Rust/Axum API health endpoint without exposing secrets.</p>
		</div>
		<button type="button" class="btn-primary" onclick={checkApiHealth} disabled={healthState === 'loading'}>
			{healthState === 'loading' ? 'Checking...' : 'Check API Health'}
		</button>
	</div>

	{#if healthState === 'idle'}
		<p class="status-note">No health check run yet in this browser session.</p>
	{:else if healthData}
		<dl class="health-grid">
			<div>
				<dt>Status</dt>
				<dd>{healthData.status ?? 'unavailable'}</dd>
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
		{#if healthData.error}
			<p class="error-banner" role="alert">{healthData.error}</p>
		{/if}
	{/if}
</section>

<section aria-labelledby="roles-heading" class="roles-section">
	<h2 id="roles-heading">Planned Role Workspaces</h2>
	<div class="role-grid">
		<article class="card">
			<h3>Counsellor</h3>
			<p class="muted">Assigned leads, counselling pipeline, tasks, masked contact cards, and unified timeline.</p>
			<p class="empty-badge">Scheduled: Phases 2–5</p>
		</article>
		<article class="card">
			<h3>Team Lead</h3>
			<p class="muted">Team queue, lead allocation, and follow-up oversight.</p>
			<p class="empty-badge">Scheduled: Phases 2–5</p>
		</article>
		<article class="card">
			<h3>Manager</h3>
			<p class="muted">Aggregate funnel, enrolled device approvals, audit ledger, and advisory risk review.</p>
			<p class="empty-badge">Scheduled: Phases 3–6</p>
		</article>
	</div>
</section>

<style>
	h1 {
		margin: 0 0 0.5rem;
		font-size: 1.625rem;
	}

	h2 {
		margin: 0 0 0.375rem;
		font-size: 1.125rem;
	}

	h3 {
		margin: 0 0 0.375rem;
		font-size: 1rem;
	}

	.lead-copy,
	.muted {
		color: var(--text-muted);
		margin: 0;
		line-height: 1.5;
	}

	.workspace-intro {
		margin-bottom: 1.25rem;
	}

	.card {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: 8px;
		padding: 1.25rem;
	}

	.health-card {
		margin-bottom: 1.5rem;
	}

	.card-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		flex-wrap: wrap;
	}

	.btn-primary {
		background: var(--accent);
		color: #ffffff;
		border: none;
		border-radius: 6px;
		padding: 0.5rem 0.875rem;
		font-weight: 600;
		cursor: pointer;
	}

	.btn-primary:disabled {
		opacity: 0.65;
		cursor: not-allowed;
	}

	.status-note {
		margin: 1rem 0 0;
		color: var(--text-muted);
		font-size: 0.9375rem;
	}

	.health-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
		gap: 0.75rem;
		margin: 1rem 0 0;
		padding-top: 1rem;
		border-top: 1px solid var(--border);
	}

	dt {
		font-size: 0.75rem;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--text-muted);
	}

	dd {
		margin: 0.25rem 0 0;
		font-weight: 600;
	}

	.error-banner {
		margin: 0.875rem 0 0;
		padding: 0.625rem 0.75rem;
		border-radius: 6px;
		background: var(--err-subtle);
		color: var(--err);
		font-size: 0.875rem;
	}

	.roles-section {
		margin-top: 1rem;
	}

	.role-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
		gap: 1rem;
		margin-top: 0.75rem;
	}

	.empty-badge {
		margin: 0.875rem 0 0;
		display: inline-block;
		font-size: 0.75rem;
		font-weight: 600;
		padding: 0.2rem 0.5rem;
		border-radius: 4px;
		background: var(--surface-muted);
		color: var(--text-muted);
	}
</style>
