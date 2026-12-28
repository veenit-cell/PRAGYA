<script lang="ts">
	let px = $state(0);
	let py = $state(0);

	function handlePointerMove(e: PointerEvent) {
		const el = e.currentTarget as HTMLElement;
		const rect = el.getBoundingClientRect();
		if (rect.width <= 0 || rect.height <= 0) return;
		const nx = ((e.clientX - rect.left) / rect.width) * 2 - 1;
		const ny = ((e.clientY - rect.top) / rect.height) * 2 - 1;
		px = Math.max(-1, Math.min(1, nx));
		py = Math.max(-1, Math.min(1, ny));
	}

	function handlePointerLeave() {
		px = 0;
		py = 0;
	}
</script>

<div
	class="hairline-stage"
	aria-hidden="true"
	style="--hx: {px.toFixed(3)}; --hy: {py.toFixed(3)};"
	onpointermove={handlePointerMove}
	onpointerleave={handlePointerLeave}
>
	<div class="stage-meta">
		<span class="reg-code">FIG. 01 · VAULT SEAL</span>
		<span class="reg-coords">ISO-45° / 1PX</span>
	</div>

	<svg
		class="iso-svg"
		viewBox="0 0 280 156"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
		role="presentation"
	>
		<!-- Subtle architectural registration grid -->
		<g class="layer-grid" stroke="currentColor" stroke-opacity="0.14" stroke-width="1">
			<line x1="20" y1="24" x2="260" y2="24" stroke-dasharray="2 4" />
			<line x1="20" y1="78" x2="260" y2="78" stroke-dasharray="2 4" />
			<line x1="20" y1="132" x2="260" y2="132" stroke-dasharray="2 4" />
			<line x1="140" y1="12" x2="140" y2="144" stroke-dasharray="2 4" />
			<path d="M22 18 H30 M26 14 V22" />
			<path d="M250 138 H258 M254 134 V142" />
		</g>

		<!-- Outer isometric containment plane -->
		<g class="layer-base" stroke="currentColor" stroke-width="1">
			<polygon
				points="140,26 226,64 140,102 54,64"
				stroke-opacity="0.45"
				fill="currentColor"
				fill-opacity="0.025"
			/>
			<polyline points="54,64 54,96 140,134 226,96 226,64" stroke-opacity="0.28" />
			<line x1="140" y1="102" x2="140" y2="134" stroke-opacity="0.28" />
		</g>

		<!-- Mid-layer isometric sealed envelope / PII partition -->
		<g class="layer-mid" stroke="#6366F1" stroke-width="1.2">
			<polygon
				points="140,38 202,65 140,92 78,65"
				fill="#FFFFFF"
				fill-opacity="0.85"
				stroke-opacity="0.9"
			/>
			<polyline points="84,65 140,78 196,65" stroke-opacity="0.65" />
			<line x1="112" y1="78" x2="168" y2="78" stroke-opacity="0.4" stroke-dasharray="3 3" />
		</g>

		<!-- Foreground precision shield reticle -->
		<g class="layer-top" stroke="#0F172A" stroke-width="1.2">
			<polygon points="140,48 164,59 164,74 140,86 116,74 116,59" fill="#FFFFFF" />
			<circle cx="140" cy="66" r="4.5" stroke="#06B6D4" stroke-width="1.4" />
			<line x1="140" y1="54" x2="140" y2="61.5" stroke-opacity="0.45" />
			<line x1="140" y1="70.5" x2="140" y2="80" stroke-opacity="0.45" />
		</g>
	</svg>
</div>

<style>
	.hairline-stage {
		position: relative;
		border-bottom: 1px solid var(--border);
		padding: 0.75rem 1rem 0.65rem;
		color: #0F172A;
		background: var(--bg);
		overflow: hidden;
		user-select: none;
	}

	.stage-meta {
		display: flex;
		justify-content: space-between;
		align-items: center;
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: 11px;
		letter-spacing: 0.06em;
		color: var(--muted);
		margin-bottom: 0.2rem;
	}

	.iso-svg {
		display: block;
		width: 100%;
		height: 132px;
	}

	.iso-svg line,
	.iso-svg polygon,
	.iso-svg polyline,
	.iso-svg path,
	.iso-svg circle {
		vector-effect: non-scaling-stroke;
	}

	.layer-base,
	.layer-mid,
	.layer-top {
		transition: transform 0.24s cubic-bezier(0.22, 1, 0.36, 1);
		transform-box: fill-box;
		transform-origin: center;
	}

	.layer-base {
		transform: translate3d(calc(var(--hx, 0) * -2.5px), calc(var(--hy, 0) * -1.5px), 0);
	}

	.layer-mid {
		transform: translate3d(calc(var(--hx, 0) * 4px), calc(var(--hy, 0) * 2.5px), 0);
	}

	.layer-top {
		transform: translate3d(calc(var(--hx, 0) * 7.5px), calc(var(--hy, 0) * 5px), 0);
	}

	@media (prefers-reduced-motion: reduce) {
		.layer-base,
		.layer-mid,
		.layer-top {
			transition: none;
			transform: none;
		}
	}
</style>
