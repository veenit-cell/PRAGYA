<script lang="ts">
	import IntakeForm from '#lib/components/IntakeForm.svelte';
</script>

<svelte:head>
	<title>Admissions Intake — PRAGYA CRM</title>
</svelte:head>

<div class="intake-editorial-shell">
	<header class="editorial-head">
		<div class="kicker-row">
			<span class="kicker">ADMISSIONS DESK · INGRESS 01</span>
			<span class="route-pill">POST /intake → Sealed Vault</span>
		</div>
		<h1>Public Lead Intake</h1>
		<p class="lead-copy">
			Capture synthetic student enquiries through the restricted intake route and verify masked
			counsellor allocation without retaining raw identifiers in the browser.
		</p>
	</header>

	<IntakeForm />
</div>

<style>
	.intake-editorial-shell {
		--surface-paper: #fcfbf8;
		--surface-stone: #f3f1ec;
		--ink-primary: #131820;
		--ink-muted: #525965;
		--hairline: #ddd8ce;
		--hairline-strong: #c2bba9;
		--cobalt: #1b43a8;
		--cobalt-hover: #143382;
	}

	.editorial-head {
		border-bottom: 1px solid var(--hairline);
		padding-bottom: 1.15rem;
		margin-bottom: 1.5rem;
	}

	.kicker-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		flex-wrap: wrap;
		margin-bottom: 0.5rem;
	}

	.kicker {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: 0.72rem;
		font-weight: 600;
		letter-spacing: 0.08em;
		color: var(--ink-muted);
	}

	.route-pill {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: 0.72rem;
		color: #14532d;
		background: #edf7f1;
		border: 1px solid #cce6d5;
		border-radius: 4px;
		padding: 0.14rem 0.5rem;
	}

	h1 {
		margin: 0;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: clamp(1.65rem, 2.4vw, 2.05rem);
		font-weight: 600;
		letter-spacing: -0.02em;
		line-height: 1.15;
		color: var(--ink-primary);
	}

	.lead-copy {
		margin: 0.45rem 0 0;
		max-width: 62ch;
		font-size: 0.94rem;
		line-height: 1.5;
		color: var(--ink-muted);
	}
</style>
