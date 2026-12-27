<script lang="ts">
	import { formatOwnerLabel } from '#lib/preview/synthetic.ts';
	import type { MaskedLead } from '#lib/types.ts';

	let { lead }: { lead: MaskedLead } = $props();
</script>

<section class="card contact-card" aria-labelledby="masked-contact-heading">
	<div class="header-row">
		<div>
			<h3 id="masked-contact-heading">Masked Contact Card</h3>
			<p class="muted caption">
				Raw identifiers remain sealed in the vault and are resolved only inside the communication
				gateway.
			</p>
		</div>
		<span class="badge badge-ok">Masked Only</span>
	</div>

	<dl class="contact-grid">
		<div>
			<dt>Phone (Masked)</dt>
			<dd class="mono">{lead.masked_phone ?? 'Not provided'}</dd>
		</div>
		<div>
			<dt>Email (Masked)</dt>
			<dd class="mono">{lead.masked_email ?? 'Not provided'}</dd>
		</div>
		<div>
			<dt>Assigned Owner</dt>
			<dd>{formatOwnerLabel(lead.owner_id)}</dd>
		</div>
		<div>
			<dt>Stage &amp; Source</dt>
			<dd>{lead.stage} · {lead.source}</dd>
		</div>
		<div>
			<dt>Opaque Lead ID</dt>
			<dd class="mono id-text">{lead.id}</dd>
		</div>
		<div>
			<dt>Programme</dt>
			<dd>{lead.programme}</dd>
		</div>
	</dl>

	<p class="safeguard-note">
		Bulk export and plaintext contact reveal are disabled by policy. Every record view is scoped
		and audited.
	</p>
</section>

<style>
	h3 {
		margin: 0 0 0.2rem;
		font-size: 1rem;
	}

	.caption {
		margin: 0;
		font-size: 0.8125rem;
	}

	.header-row {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.75rem;
	}

	.contact-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.85rem;
		margin: 1rem 0 0;
		padding-top: 0.9rem;
		border-top: 1px solid var(--border);
	}

	dt {
		font-size: 0.75rem;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--text-muted);
	}

	dd {
		margin: 0.2rem 0 0;
		font-weight: 600;
		font-size: 0.9rem;
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
	}

	.id-text {
		font-size: 0.78rem;
		word-break: break-all;
	}

	.safeguard-note {
		margin: 0.9rem 0 0;
		padding: 0.55rem 0.75rem;
		border-radius: 6px;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		font-size: 0.78rem;
		color: var(--text-muted);
	}
</style>
