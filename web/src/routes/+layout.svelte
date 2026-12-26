<script lang="ts">
	import '../app.css';
	let { children } = $props();
</script>

<div class="app-shell">
	<header class="topbar">
		<div class="brand">
			<span class="brand-mark" aria-hidden="true">P</span>
			<div>
				<strong>PRAGYA CRM</strong>
				<span class="subtitle">NOVA 2026 Admissions Workspace</span>
			</div>
		</div>
		<span class="phase-pill">Phase 1 Skeleton</span>
	</header>

	<main class="main-content">
		{@render children()}
	</main>
</div>

<style>
	.app-shell {
		min-height: 100vh;
		display: flex;
		flex-direction: column;
	}

	.topbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.875rem 1.5rem;
		background: var(--surface);
		border-bottom: 1px solid var(--border);
	}

	.brand {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.brand-mark {
		width: 2rem;
		height: 2rem;
		border-radius: 6px;
		background: var(--accent);
		color: #ffffff;
		display: grid;
		place-items: center;
		font-weight: 700;
	}

	.subtitle {
		display: block;
		font-size: 0.8125rem;
		color: var(--text-muted);
	}

	.phase-pill {
		font-size: 0.75rem;
		font-weight: 600;
		padding: 0.25rem 0.625rem;
		border-radius: 999px;
		background: var(--accent-subtle);
		color: var(--accent);
	}

	.main-content {
		flex: 1;
		max-width: 1120px;
		width: 100%;
		margin: 0 auto;
		padding: 1.5rem;
	}
</style>
