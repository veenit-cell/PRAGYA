<script lang="ts">
	import { goto } from '$app/navigation';
	import AccessPanel from '#lib/components/AccessPanel.svelte';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';

	$effect(() => {
		if (workspaceUi.sessionStatus === 'authenticated') {
			void goto(workspaceUi.sessionRole === 'manager' ? '/analytics' :
				workspaceUi.sessionRole === 'team_lead' ? '/team' : '/dashboard');
		}
	});
</script>

<svelte:head>
	<title>Staff sign in — PRAGYA</title>
	<meta name="description" content="Sign in to the PRAGYA admissions workspace on an enrolled device." />
</svelte:head>

<div class="login-page">
	<div class="intro">
		<a href="/intake" class="wordmark" aria-label="PRAGYA public intake">P <span>PRAGYA</span></a>
		<div class="intro-copy">
			<p class="eyebrow">Admissions operations</p>
			<h1>One workspace for every admissions conversation.</h1>
			<p>Manage assigned enquiries, follow-ups, reporting and advisory session risk with role-based access.</p>
		</div>
		<p class="intro-foot">Staff access requires an approved network and enrolled device.</p>
	</div>
	<div class="form-side">
		<div class="form-wrap">
			<p class="eyebrow">Secure staff access</p>
			{#if workspaceUi.sessionStatus === 'unauthenticated' && workspaceUi.sessionNotice}
				<p class="session-note" role="status">{workspaceUi.sessionNotice}</p>
			{/if}
			<AccessPanel loginOnly />
			<p class="help">Need device enrollment or a staff account? Contact your organization administrator through the approved private channel. There is no public self-enrollment.</p>
			<a href="/intake" class="public-link">Go to public student intake</a>
		</div>
	</div>
</div>

<style>
	.login-page { min-height: 100vh; display: grid; grid-template-columns: minmax(320px, 44%) minmax(0, 1fr); background: var(--card); }
	.intro { display: flex; flex-direction: column; justify-content: space-between; gap: 3rem; padding: clamp(2rem, 5vw, 5rem); background: #172033; color: #f8fafc; }
	.wordmark { align-self: flex-start; display: flex; align-items: center; gap: .7rem; color: white; text-decoration: none; font-weight: 800; font-size: 20px; letter-spacing: -.03em; }
	.wordmark:first-letter { color: #a5b4fc; }
	.intro-copy { max-width: 430px; }
	.eyebrow { margin: 0 0 1rem; text-transform: uppercase; letter-spacing: .11em; font-size: 11px; font-weight: 700; color: #a5b4fc; }
	h1 { margin: 0; color: white; font-size: clamp(2.2rem, 4vw, 4rem); line-height: 1.08; letter-spacing: -.055em; font-weight: 650; }
	.intro-copy > p:last-child { margin: 1.4rem 0 0; color: #cbd5e1; font-size: 15px; line-height: 1.7; }
	.intro-foot { margin: 0; color: #aebcd0; font-size: 12px; }
	.form-side { display: grid; place-items: center; padding: 2rem; }
	.form-wrap { width: min(100%, 540px); }
	.form-wrap > .eyebrow { color: var(--primary-ink); }
	.help { color: var(--text-muted); font-size: 12px; line-height: 1.6; margin: 1rem 0 .6rem; }
	.session-note { padding: .75rem 1rem; border: 1px solid var(--border); border-radius: 8px; color: var(--text); background: var(--surface-subtle); }
	.public-link { color: var(--primary-ink); font-weight: 600; font-size: 13px; }
	@media (max-width: 800px) { .login-page { grid-template-columns: 1fr; } .intro { padding: 1.5rem; gap: 1.5rem; } .intro-copy h1 { font-size: 1.7rem; } .intro-copy > p:last-child, .intro-foot { display: none; } .form-side { padding: 1.25rem; } }
</style>
