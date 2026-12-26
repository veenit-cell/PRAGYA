<script lang="ts">
	export interface TableColumn {
		key: string;
		label: string;
		mono?: boolean;
	}

	let {
		caption,
		columns,
		rows
	}: {
		caption: string;
		columns: TableColumn[];
		rows: Record<string, string>[];
	} = $props();
</script>

<div class="table-responsive">
	<table class="data-table">
		<caption class="sr-only">{caption}</caption>
		<thead>
			<tr>
				{#each columns as col}
					<th scope="col">{col.label}</th>
				{/each}
			</tr>
		</thead>
		<tbody>
			{#each rows as row}
				<tr>
					{#each columns as col}
						<td class={col.mono ? 'mono' : ''}>{row[col.key] ?? '—'}</td>
					{/each}
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	.data-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 0.84rem;
	}

	th,
	td {
		text-align: left;
		padding: 0.55rem 0.65rem;
		border-bottom: 1px solid var(--border);
	}

	th {
		font-size: 0.75rem;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--text-muted);
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
	}
</style>
