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

<div class="table-responsive table-scroll">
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
	.table-scroll {
		max-height: 360px;
		overflow: auto;
		border: 1px solid var(--border);
		border-radius: 12px;
	}

	.data-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 0.875rem;
	}

	thead th {
		position: sticky;
		top: 0;
		z-index: 1;
		background: var(--bg);
		text-align: left;
		padding: 0.65rem 0.8rem;
		border-bottom: 1px solid var(--border);
		font-size: 0.75rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--muted);
	}

	tbody td {
		text-align: left;
		padding: 0.68rem 0.8rem;
		border-bottom: 1px solid var(--border);
	}

	tbody tr:last-child td {
		border-bottom: 0;
	}

	tbody tr:hover {
		background: var(--bg);
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-variant-numeric: tabular-nums;
	}
</style>
