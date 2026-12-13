<script lang="ts">
	import { Chart, LineController, LineElement, LinearScale, PointElement, Tooltip } from 'chart.js';
	import { num } from './plan';
	import { formatDate } from './utils';

	Chart.register(LineController, LineElement, LinearScale, PointElement, Tooltip);
	let { points, label, unit, goal }: {
		points: { date: string; value: number }[];
		label: string;
		unit: string;
		goal?: number;
	} = $props();
	let canvas = $state<HTMLCanvasElement>();
	let sorted = $derived([...points].sort((a, b) => a.date.localeCompare(b.date)));

	$effect(() => {
		if (!canvas || sorted.length < 2) return;
		const rows = sorted;
		const data = rows.map(p => ({ x: Date.parse(p.date), y: p.value }));
		const target = goal;
		const chart = new Chart(canvas, {
			type: 'line',
			data: {
				datasets: [
					{ data, label, borderColor: '#34d399', backgroundColor: '#34d399', borderWidth: 2,
						pointRadius: data.length > 45 ? 2 : 4, pointHoverRadius: 6 },
					...(target ? [{
						data: [{ x: data[0].x, y: target }, { x: data[data.length - 1].x, y: target }],
						label: 'Meta personal', borderColor: '#a3a3a3', pointRadius: 0, borderWidth: 1, borderDash: [5, 5]
					}] : [])
				]
			},
			options: {
				responsive: true, maintainAspectRatio: false, animation: false, locale: 'es-AR',
				interaction: { intersect: false, mode: 'nearest', axis: 'x' },
				scales: {
					x: { type: 'linear', display: false, bounds: 'data' },
					y: { grace: '10%', grid: { color: '#333333' }, ticks: { color: '#a3a3a3', maxTicksLimit: 5 } }
				},
				plugins: {
					tooltip: {
						filter: ctx => ctx.datasetIndex === 0,
						callbacks: {
							title: items => items.length ? formatDate(rows[items[0].dataIndex].date) : '',
							label: ctx => label + ' · ' + num(rows[ctx.dataIndex].value) + ' ' + unit
						}
					}
				}
			}
		});
		return () => chart.destroy();
	});
</script>

{#if sorted.length >= 2}
	<div class="relative h-40 mt-3">
		<canvas bind:this={canvas} aria-label="{label} de {num(sorted[0].value)} a {num(sorted[sorted.length - 1].value)} {unit}"></canvas>
	</div>
	<div class="flex justify-between text-xs text-text-secondary mt-2 flex-wrap gap-2">
		<span>{formatDate(sorted[0].date)}</span>
		{#if goal}<span>┄ Meta personal de {num(goal)} {unit}</span>{/if}
		<span>{formatDate(sorted[sorted.length - 1].date)}</span>
	</div>
{:else if sorted.length}
	<p class="mt-3 text-sm text-text-secondary">Con otra medición de {label.toLowerCase()} vas a ver la tendencia.</p>
{:else}
	<p class="mt-3 text-sm text-text-secondary">Todavía no hay mediciones de {label.toLowerCase()}.</p>
{/if}
