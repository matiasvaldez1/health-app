<script lang="ts">
	import { onMount } from 'svelte';
	import { beforeNavigate } from '$app/navigation';
	import Trend from '$lib/Trend.svelte';
	import { dayTotals, meals, num, weekTotals, withCheckups } from '$lib/plan';
	import { createWeight, getMenu, getSettings, listPlan, listWeights, savePlan, updateWeight } from '$lib/api';
	import { menuForDay, type Dish } from '$lib/menu';
	import type { AppSettings, PlanDay, PlanRecord, WeightEntry } from '$lib/types';
	import { daysAgo, formatDate, today } from '$lib/utils';

	const date = today();
	const monthAgo = daysAgo(30);
	const sleepOptions = [6, 7, 8, 9];
	const hungerLabels = ['Nada', 'Poca', 'Normal', 'Bastante', 'Mucha'];

	let day = $state<PlanDay>({ kind: 'day', date });
	let records = $state<PlanRecord[]>([]);
	let planned = $state<Dish[]>([]);
	let weights = $state<WeightEntry[]>([]);
	let settings = $state<AppSettings>({});
	let custom = $state<Record<string, boolean>>({});
	let weightInput = $state<number>();
	let loading = $state(true);
	let error = $state('');
	let saveState = $state<'idle' | 'pending' | 'saving' | 'saved'>('idle');
	let timer: ReturnType<typeof setTimeout> | undefined;
	let queue = Promise.resolve();

	let totals = $derived(dayTotals(day));
	let days = $derived([day, ...records.filter((r): r is PlanDay => r.kind === 'day' && r.date !== date)]);
	let weekly = $derived(weekTotals(days, date));
	let controls = $derived(records.filter(r => r.kind === 'checkup'));
	let lastControl = $derived(controls[0]);
	let allWeights = $derived(withCheckups(weights, records));
	let todayWeight = $derived(weights.find(w => w.date === date));
	let currentWeight = $derived(allWeights[0]?.weight_kg);
	let recentWeights = $derived(allWeights.filter(w => w.date >= monthAgo));
	let toGoal = $derived(settings.weight_goal && currentWeight ? currentWeight - settings.weight_goal : null);
	let remaining = $derived(Math.max(0, 2350 - totals.kcal));

	onMount(() => {
		Promise.all([listPlan(), getMenu(date), listWeights(undefined, date), getSettings()])
			.then(([plan, menu, w, s]) => {
				records = plan;
				day = { kind: 'day', date, ...plan.find((r): r is PlanDay => r.kind === 'day' && r.date === date) };
				planned = menuForDay(menu, date);
				weights = w;
				settings = s;
				weightInput = w.find(x => x.date === date)?.weight_kg;
				meals.forEach(([key], i) => custom[key] = !!day[key] && day[key] !== kcalFor(i));
			})
			.catch(e => error = String(e))
			.finally(() => loading = false);
		return () => { if (timer) { clearTimeout(timer); void flush(); } };
	});

	beforeNavigate(() => { if (timer) { clearTimeout(timer); timer = undefined; void flush(); } });

	function kcalFor(i: number) {
		return planned[i]?.kcal ?? meals[i][2];
	}

	// Every change is saved shortly after, in order, so quick taps don't race each other.
	function changed() {
		saveState = 'pending';
		error = '';
		if (timer) clearTimeout(timer);
		timer = setTimeout(() => { timer = undefined; void flush(); }, 500);
	}

	function flush() {
		const snapshot = $state.snapshot(day);
		for (const [key] of meals) if (!(Number(snapshot[key]) > 0)) snapshot[key] = null;
		queue = queue.then(async () => {
			saveState = 'saving';
			try {
				await savePlan(snapshot);
				if (!timer) saveState = 'saved';
			} catch (e) {
				error = String(e);
				saveState = 'idle';
			}
		});
		return queue;
	}

	function ate(i: number) {
		const [key] = meals[i];
		day[key] = day[key] && !custom[key] ? null : kcalFor(i);
		custom[key] = false;
		changed();
	}

	function other(i: number) {
		const [key] = meals[i];
		custom[key] = !custom[key];
		day[key] = null;
		changed();
	}

	function walk(minutes: number) {
		const total = Math.max(0, totals.walk + minutes);
		day.walk_am = Math.min(total, 30) || null;
		day.walk_pm = total > 30 ? total - 30 : null;
		changed();
	}

	async function saveWeight() {
		if (!weightInput || weightInput <= 0) return;
		error = '';
		try {
			const saved = todayWeight?.id != null
				? await updateWeight(todayWeight.id, { weight_kg: weightInput })
				: await createWeight({ weight_kg: weightInput, date });
			weights = [saved, ...weights.filter(w => w.id !== saved.id)];
		} catch (e) {
			error = String(e);
		}
	}
</script>

<div class="tracker max-w-5xl">
	<header class="flex items-baseline justify-between flex-wrap gap-2 mb-5">
		<div>
			<h2 class="text-2xl font-bold">Hoy</h2>
			<p class="muted capitalize">{new Date(date + 'T12:00:00').toLocaleDateString('es-AR', { weekday: 'long', day: 'numeric', month: 'long' })}</p>
		</div>
		<span class="muted" role="status">
			{saveState === 'saving' || saveState === 'pending' ? 'Guardando…' : saveState === 'saved' ? 'Guardado ✓' : ''}
		</span>
	</header>

	{#if loading}
		<p class="muted">Cargando…</p>
	{:else}
		<div class="layout">
			<div class="flex flex-col gap-4 min-w-0">
				<section class="panel">
					<div class="flex justify-between items-baseline gap-2 flex-wrap">
						<h3>Comidas</h3>
						<span><strong class="text-lg">{num(totals.kcal)}</strong> <span class="muted">/ 2.300–2.400 kcal</span></span>
					</div>
					<div class="bar" class:warning={totals.kcal > 2400}><span style:width="{Math.min(100, totals.kcal / 24)}%"></span></div>
					{#each meals as [key, name], i}
						{@const dish = planned[i]}
						{@const done = !!day[key]}
						<div class="meal" class:done>
							<div class="min-w-0">
								<span class="muted small">{dish?.time ?? ''} · {name}</span>
								<p class="dish">{custom[key] ? 'Otra comida' : dish?.name ?? name}</p>
								{#if !custom[key]}<span class="muted small">{num(kcalFor(i))} kcal</span>{/if}
							</div>
							<div class="actions">
								{#if custom[key]}
									<input type="number" min="1" placeholder="kcal" aria-label="kcal de {name}" bind:value={day[key]}
										oninput={changed} />
								{:else}
									<button class="check" aria-pressed={done} onclick={() => ate(i)}>{done ? '✓ Comí' : 'Comí esto'}</button>
								{/if}
								<button class="link" onclick={() => other(i)}>{custom[key] ? 'Cancelar' : 'Otra cosa'}</button>
							</div>
						</div>
					{/each}
					<p class="muted small mt-3">
						{#if totals.count === 4}
							{totals.kcal < 2000 ? 'Quedaste debajo del mínimo de 2.000 kcal.' : totals.kcal > 2400 ? 'Te pasaste un poco del rango.' : 'Día completo y en rango.'}
						{:else}
							Te quedan unas {num(remaining)} kcal para el día.
						{/if}
						<a class="text-accent" href="/menu">Cambiar el menú</a>
					</p>
				</section>

				<section class="panel grid gap-5 sm:grid-cols-2">
					<div>
						<div class="flex justify-between items-baseline"><h3>Caminata</h3><span><strong>{totals.walk}</strong> <span class="muted">/ 60 min</span></span></div>
						<div class="bar"><span style:width="{Math.min(100, totals.walk / 60 * 100)}%"></span></div>
						<div class="flex gap-2">
							<button class="secondary" onclick={() => walk(30)}>+30 min</button>
							<button class="secondary" onclick={() => walk(15)}>+15</button>
							{#if totals.walk}<button class="link" onclick={() => walk(-15)}>−15</button>{/if}
						</div>
					</div>
					<div>
						<div class="flex justify-between items-baseline"><h3>Sueño</h3><span class="muted">meta 8 h</span></div>
						<div class="flex gap-2 mt-3 flex-wrap">
							{#each sleepOptions as hours}
								<button class="chip" aria-pressed={day.sleep === hours} onclick={() => { day.sleep = day.sleep === hours ? null : hours; changed(); }}>{hours} h</button>
							{/each}
						</div>
					</div>
					<div>
						<h3>Calistenia</h3>
						<button class="chip mt-3" aria-pressed={!!day.sessions} onclick={() => { day.sessions = day.sessions ? null : 1; changed(); }}>
							{day.sessions ? '✓ Entrené hoy' : 'Entrené hoy'}
						</button>
						<span class="muted small ml-2">{weekly.sessions}/3 esta semana</span>
					</div>
					<div>
						<h3>Hambre</h3>
						<div class="flex gap-1 mt-3" role="radiogroup" aria-label="Hambre del 1 al 5">
							{#each hungerLabels as label, i}
								<button class="chip square" role="radio" aria-checked={day.hunger === i + 1} title={label}
									onclick={() => { day.hunger = day.hunger === i + 1 ? null : i + 1; changed(); }}>{i + 1}</button>
							{/each}
						</div>
					</div>
				</section>

				<details class="panel">
					<summary class="muted">Notas y rendimiento {day.notes ? '·  ✎' : ''}</summary>
					<textarea rows="3" class="w-full mt-3" placeholder="Ejercicios, repeticiones, cómo te sentiste…" bind:value={day.notes} oninput={changed}></textarea>
				</details>
			</div>

			<aside class="flex flex-col gap-4 min-w-0">
				<section class="panel">
					<h3>Peso</h3>
					{#if currentWeight}
						<p class="mt-2"><strong class="text-2xl">{num(currentWeight)}</strong> kg
							<span class="muted small">· {formatDate(allWeights[0].date)}</span></p>
						{#if toGoal != null}
							<p class="muted small">{toGoal > 0 ? num(Number(toGoal.toFixed(1))) + ' kg para tu meta de ' + num(settings.weight_goal!) + ' kg' : '¡Llegaste a tu meta!'}</p>
						{/if}
					{/if}
					<form class="flex gap-2 mt-3" onsubmit={e => { e.preventDefault(); void saveWeight(); }}>
						<input type="number" step="0.1" min="1" placeholder="Pesaje de hoy" aria-label="Peso de hoy en kg" bind:value={weightInput} class="flex-1" />
						<button class="secondary" disabled={!weightInput || weightInput === todayWeight?.weight_kg}>{todayWeight ? 'Actualizar' : 'Guardar'}</button>
					</form>
					{#if recentWeights.length >= 2}
						<Trend points={recentWeights.map(w => ({ date: w.date, value: w.weight_kg }))} label="Peso" unit="kg" goal={settings.weight_goal} />
					{/if}
				</section>

				<section class="panel">
					<h3>Esta semana</h3>
					<ul class="mt-2 flex flex-col gap-1">
						<li class="flex justify-between"><span class="muted">Calistenia</span><span>{weekly.sessions}/3 clases</span></li>
						<li class="flex justify-between"><span class="muted">Caminata</span><span>{weekly.walk}/420 min</span></li>
						<li class="flex justify-between"><span class="muted">Días en rango</span><span>{weekly.targetDays}/7</span></li>
					</ul>
					<a class="text-accent small block mt-3" href="/plan">Ver o editar días anteriores</a>
				</section>

				<a class="panel block hover-panel" href="/checkups">
					<h3>Último control</h3>
					{#if lastControl}
						<p class="muted small">{formatDate(lastControl.date)}</p>
						<p class="mt-1">
							{#each [['waist_cm', 'cm cintura'], ['fat_pct', '% grasa'], ['muscle_kg', 'kg músculo']] as [key, unit], i}
								{#if lastControl.measurements[key] != null}{i ? ' · ' : ''}{num(lastControl.measurements[key]!)} {unit}{/if}
							{/each}
						</p>
					{:else}
						<p class="text-accent small mt-1">Cargar el primer control</p>
					{/if}
				</a>
			</aside>
		</div>
	{/if}
	{#if error}<div role="alert" class="mt-3 text-red-400">{error}</div>{/if}
</div>

<style>
	h3 { font-weight: 600; font-size: 16px; }
	.muted { color: var(--color-text-secondary); }
	.small { font-size: 12px; }
	.layout { display: grid; gap: 16px; grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr); align-items: start; }
	@media (max-width: 860px) { .layout { grid-template-columns: minmax(0, 1fr); } }
	.bar { height: 6px; background: #454545; border-radius: 4px; margin: 10px 0 12px; overflow: hidden; }
	.bar span { display: block; height: 100%; background: var(--color-accent); border-radius: inherit; transition: width .2s; }
	.bar.warning span { background: var(--color-warning); }
	.meal { display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 10px 0; border-top: 1px solid var(--color-border); }
	.meal .dish { font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.meal.done .dish { color: var(--color-text-secondary); }
	.actions { display: flex; align-items: center; gap: 10px; flex-shrink: 0; }
	.actions input { width: 90px; text-align: right; }
	.check, .chip { border: 1px solid #464646; background: var(--color-bg-tertiary); border-radius: 999px; padding: 6px 14px; white-space: nowrap; }
	.check:hover, .chip:hover { border-color: var(--color-accent); }
	.check[aria-pressed=true], .chip[aria-pressed=true], .chip[aria-checked=true] { background: var(--color-accent); border-color: var(--color-accent); color: #061b12; font-weight: 600; }
	.square { width: 34px; padding: 6px 0; border-radius: 8px; }
	.link { color: var(--color-accent); font-size: 13px; }
	.hover-panel:hover { border-color: var(--color-accent); }
</style>
