<script lang="ts">
	import { onMount } from 'svelte';
	import { beforeNavigate } from '$app/navigation';
	import { listPlan, savePlan, deletePlan, getMenu } from '$lib/api';
	import { menuForDay, type Dish } from '$lib/menu';
	import type { PlanDay } from '$lib/types';
	import { dayTotals, meals, num, shiftDate, weekOf, weekTotals } from '$lib/plan';
	import { today, formatDate } from '$lib/utils';

	const walks = [['walk_am', 'Mañana'], ['walk_pm', 'Tarde o noche']] as const;
	const labels = ['Lun', 'Mar', 'Mié', 'Jue', 'Vie', 'Sáb', 'Dom'];
	let days = $state<PlanDay[]>([]);
	let day = $state<PlanDay>({ kind: 'day', date: today() });
	let busy = $state(false);
	let ready = $state(false);
	let dirty = $state(false);
	let error = $state('');
	let status = $state('');
	let removing = $state(false);
	let planned = $state<Dish[] | null>(null);
	let week = $derived(weekOf(day.date));
	let totals = $derived(dayTotals(day));
	let existing = $derived(days.find(d => d.date === day.date));
	let weekDays = $derived(week.map(date => date === day.date ? day : days.find(d => d.date === date)));
	let weekly = $derived(weekTotals(weekDays.filter(d => d != null), day.date));
	let belowFloor = $derived(totals.kcal < 2000 && (totals.count === 4 || (day.date < today() && totals.kcal > 0)));

	onMount(() => {
		listPlan().then(records => {
			days = records.filter(r => r.kind === 'day');
			select(today());
			ready = true;
		}).catch(e => error = String(e));
	});

	beforeNavigate(({ cancel }) => {
		if (busy || (dirty && !confirm('¿Salir sin guardar los cambios del día?'))) cancel();
	});

	function select(date: string) {
		if ((date === day.date && ready) || !date || date > today() || busy || (dirty && !confirm('¿Cambiar de día sin guardar?'))) return;
		day = { kind: 'day', date, ...days.find(d => d.date === date) };
		dirty = removing = false;
		status = error = '';
		planned = null;
		getMenu(date).then(m => { if (day.date === date) planned = menuForDay(m, date); }).catch(() => {});
	}

	function useMenu() {
		meals.forEach(([key, , reference], i) => day[key] = planned?.[i]?.kcal ?? reference);
		touch();
	}

	function touch() {
		dirty = true;
		removing = false;
		error = status = '';
	}

	async function persist(remove: boolean) {
		busy = true;
		error = status = '';
		try {
			const others = days.filter(d => d.date !== day.date);
			if (remove) {
				await deletePlan('day', day.date);
				days = others;
				day = { kind: 'day', date: day.date };
			} else {
				const saved = await savePlan(day);
				days = [saved, ...others];
				day = { ...saved };
			}
			dirty = removing = false;
			status = remove ? 'Registro eliminado' : 'Día guardado';
		} catch (e) {
			error = String(e);
		} finally {
			busy = false;
		}
	}
</script>

<div class="tracker max-w-4xl">
	<header class="flex items-center flex-wrap justify-between gap-3 mb-5">
		<h2 class="text-2xl font-bold">Plan diario</h2>
		<div class="flex gap-2 items-center">
			<button class="secondary" onclick={() => select(today())}>Hoy</button>
			<input type="date" aria-label="Fecha del plan" value={day.date} max={today()}
				onchange={e => { select(e.currentTarget.value); e.currentTarget.value = day.date; }} />
		</div>
	</header>
	{#if ready}
		<div class="week">
			<button aria-label="Semana anterior" onclick={() => select(shiftDate(day.date, -7))}>‹</button>
			{#each week as date, i}
				{@const saved = weekDays[i]}
				{@const done = dayTotals(saved).done}
				<button disabled={date > today()} aria-pressed={date === day.date} onclick={() => select(date)}
					title="{formatDate(date)} · {done} de 7 hábitos">
					{labels[i]} <strong>{Number(date.slice(-2))}</strong>
					<span class="track"><span style:width="{done / 7 * 100}%"></span></span>
				</button>
			{/each}
			<button aria-label="Semana siguiente" disabled={week[6] >= today()}
				onclick={() => select(shiftDate(day.date, 7) > today() ? today() : shiftDate(day.date, 7))}>›</button>
		</div>

		<form onsubmit={e => { e.preventDefault(); void persist(false); }} oninput={touch}>
			<fieldset disabled={busy} class="panel">
				<div class="flex items-baseline justify-between gap-3 flex-wrap">
					<h3 class="text-base font-semibold">{formatDate(day.date)}</h3>
					<span class="text-accent">{totals.done} de 7 hábitos</span>
				</div>
				<div class="columns">
					<section>
						<div class="flex justify-between items-baseline flex-wrap gap-2">
							<h3>Comidas</h3>
							<strong class="text-lg">{num(totals.kcal)} kcal</strong>
						</div>
						<p>Objetivo de 2.300 a 2.400 kcal · mínimo 2.000</p>
						<div class="energy track" class:warning={belowFloor || totals.kcal > 2400}>
							<span style:width="{Math.min(100, totals.kcal / 26)}%"></span>
							<i></i>
						</div>
						{#each meals as [key, name, reference], i}
							{@const dish = planned?.[i]}
							<div class="row">
								<label class="flex gap-2 items-center cursor-pointer min-w-0">
									<input type="checkbox" checked={!!day[key]} onchange={e => { day[key] = e.currentTarget.checked ? dish?.kcal ?? reference : null; touch(); }} />
									<span class="min-w-0">{name}{#if dish}<small class="block truncate text-text-muted" title={dish.name}>{dish.name}</small>{/if}</span>
								</label>
								<input type="number" min="1" placeholder={String(reference)} bind:value={day[key]} aria-label="{name} en kcal" />
							</div>
						{/each}
						<label class="row">Extras (kcal)<input type="number" min="0" placeholder="0" bind:value={day.extras} /></label>
						<p>Al marcar una comida se cargan las kcal de tu <a class="text-accent" href="/menu">menú semanal</a>. Podés ajustarlas.
							<button type="button" class="text-accent underline" onclick={useMenu}>Cumplí todo el menú</button></p>
						<div class="row mt-3">
							<span>Hambre durante el día</span>
							<span class="hunger" role="radiogroup" aria-label="Hambre del 1 al 5">
								{#each [1, 2, 3, 4, 5] as level}
									<button type="button" role="radio" aria-checked={day.hunger === level} title={['Nada', 'Poca', 'Normal', 'Bastante', 'Mucha'][level - 1]}
										onclick={() => { day.hunger = day.hunger === level ? null : level; touch(); }}>{level}</button>
								{/each}
							</span>
						</div>
						{#if belowFloor}
							<p class="text-warning mt-2">El total registrado está por debajo del mínimo del plan. Revisá si falta cargar algo.</p>
						{:else if totals.kcal > 2400}
							<p class="mt-2">El total supera el rango del plan.</p>
						{:else if totals.kcal >= 2300}
							<p class="text-accent mt-2">Dentro del rango del plan.</p>
						{/if}
					</section>
					<section>
						<div class="flex justify-between items-baseline gap-2">
							<h3>Caminata</h3>
							<strong class="text-lg">{totals.walk} / 60 min</strong>
						</div>
						<p>Podés sumar los 60 minutos en una sola salida.</p>
						<div class="track energy"><span style:width="{Math.min(100, totals.walk / 60 * 100)}%"></span></div>
						{#each walks as [key, label]}
							<div class="row">
								<label class="flex gap-2 items-center cursor-pointer">
									<input type="checkbox" checked={(day[key] ?? 0) >= 30} onchange={e => { day[key] = e.currentTarget.checked ? 30 : null; touch(); }} />
									{label}
								</label>
								<input type="number" min="0" max="1440" placeholder="30" aria-label="{label} en minutos" bind:value={day[key]} />
							</div>
						{/each}
						<label class="row">Sueño (horas) · meta 8<input type="number" min="0" max="24" step="0.01" placeholder="8" bind:value={day.sleep} /></label>
						<label class="row">Clases de calistenia<input type="number" min="0" max="255" placeholder="0" bind:value={day.sessions} /></label>
						<label class="block mt-2">Rendimiento y notas
							<textarea rows="2" class="mt-1 w-full" placeholder="Ejercicios, repeticiones, cómo te sentiste…" bind:value={day.notes}></textarea>
						</label>
					</section>
				</div>
				<div class="flex gap-3 items-center flex-wrap pt-4 border-t border-border">
					<button class="primary" disabled={!dirty || busy} type="submit">{busy ? 'Guardando…' : 'Guardar día'}</button>
					<span role="status" class="text-text-secondary">{dirty ? 'Cambios sin guardar' : status}</span>
					{#if existing}
						{#if removing}
							<button type="button" class="ml-auto text-red-400" onclick={() => persist(true)}>Confirmar eliminación</button>
							<button type="button" onclick={() => removing = false}>Cancelar</button>
						{:else}
							<button type="button" class="ml-auto text-text-secondary" onclick={() => removing = true}>Eliminar día</button>
						{/if}
					{/if}
				</div>
			</fieldset>
		</form>
	{:else if !error}
		<p>Cargando…</p>
	{/if}
	{#if error}<div role="alert" class="mt-3 text-red-400">{error}</div>{/if}
	{#if ready}
		<div class="flex flex-wrap gap-x-5 gap-y-1 mt-4 text-text-secondary">
			<strong class="text-text-primary">Semana</strong>
			<span>Calistenia · {weekly.sessions}/3 clases</span>
			<span>Caminata · {weekly.walk}/420 min</span>
			<span>{weekly.targetDays} días con 4 comidas en rango</span>
		</div>
		{#if weekDays.some(d => d?.sessions || d?.notes || d?.sleep != null || dayTotals(d).walk || dayTotals(d).kcal)}
			<details class="mt-4">
				<summary class="text-accent">Ver registros de la semana</summary>
				<div class="overflow-x-auto">
					<table class="text-right mt-2 w-full">
						<thead><tr><th>Día</th><th>Comidas</th><th>kcal</th><th>Caminata</th><th>Sueño</th><th>Clases</th><th>Hambre</th><th>Notas</th></tr></thead>
						<tbody>
							{#each weekDays as record, i}
								{#if record && (record.date !== day.date || dirty || existing)}
									{@const stats = dayTotals(record)}
									<tr class:text-accent={day.date === record.date}>
										<td><button class="underline" onclick={() => select(record.date)}>{labels[i]} {record.date.slice(-2)}</button></td>
										<td>{stats.count}/4</td>
										<td>{stats.kcal ? num(stats.kcal) : '—'}</td>
										<td>{stats.walk} min</td>
										<td>{record.sleep != null ? num(record.sleep) + ' h' : '—'}</td>
										<td>{record.sessions ?? '—'}</td>
										<td>{record.hunger ? record.hunger + '/5' : '—'}</td>
										<td class="whitespace-pre-wrap break-words">{record.notes || '—'}</td>
									</tr>
								{/if}
							{/each}
						</tbody>
					</table>
				</div>
			</details>
		{/if}
	{/if}
</div>

<style>
	th, td { padding: 8px 6px; border-bottom: 1px solid var(--color-border); }
	th { font-weight: 400; color: var(--color-text-secondary); font-size: 12px; }
	td:not(:last-child) { white-space: nowrap; }
	td:last-child, th:last-child { text-align: left; min-width: 110px; max-width: 260px; }
	.week { display:grid; grid-template-columns: 24px repeat(7,minmax(0,1fr)) 24px; gap:4px; margin-bottom:16px; }
	.week button { color:var(--color-text-secondary); padding:8px 1px; border-radius:7px; font-size:12px; }
	.week button:first-child, .week button:last-child { font-size:22px; }
	.week button:hover:enabled { background: var(--color-bg-hover); }
	.week button[aria-pressed=true] { background:var(--color-accent-muted); color:white; }
	.week strong { font-size:15px; color:var(--color-text-primary); }
	.track { display:block; background:#454545; height:4px; border-radius:4px; margin:6px auto 0; width:72%; position:relative; }
	.track span { display:block; height:100%; background:var(--color-accent); border-radius:inherit; }
	.energy { height:7px; width:100%; margin:12px 0; }
	.energy i { position:absolute; left:88.46%; width:3.85%; inset-block:-3px; border-inline:1px solid #eee; }
	.warning span { background:var(--color-warning); }
	.columns { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,265px),1fr)); gap:32px; margin:16px 0; }
	.row { display:flex; align-items:center; justify-content:space-between; gap:8px; margin-bottom:8px; }
	h3 { font-weight:600; font-size:16px; }
	p { font-size:13px; }
	p:not([class]) { color:var(--color-text-secondary); }
	input[type=number] { width:82px; text-align:right; }
	.hunger { display:flex; gap:4px; }
	.hunger button { width:28px; height:28px; border-radius:6px; background:var(--color-bg-tertiary); color:var(--color-text-secondary); }
	.hunger button[aria-checked=true] { background:var(--color-accent); color:#061b12; font-weight:600; }
</style>
