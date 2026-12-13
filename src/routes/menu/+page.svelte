<script lang="ts">
	import { onMount } from 'svelte';
	import { beforeNavigate } from '$app/navigation';
	import { getMenu, saveMenu } from '$lib/api';
	import {
		baseWeek, cookedFactor, ingredients, options, plannedKcal, prepList, sameDish, shopping, weekdays,
		type Dish, type Menu, type Unit
	} from '$lib/menu';
	import { num, shiftDate, weekOf } from '$lib/plan';
	import { formatDate, today } from '$lib/utils';

	const slots = ['Desayuno', 'Almuerzo', 'Merienda', 'Cena'];
	const units: Unit[] = ['g', 'ml', 'u', 'porción'];
	const tabs = [['week', 'Semana'], ['shop', 'Compras'], ['prep', 'Meal prep']] as const;
	let tab = $state<(typeof tabs)[number][0]>('week');
	let date = $state(today());
	let menu = $state<Menu | null>(null);
	let editing = $state<[number, number] | null>(null);
	let prep = $state(0);
	let servings = $state<number>();
	let busy = $state(false);
	let dirty = $state(false);
	let error = $state('');
	let status = $state('');
	let week = $derived(weekOf(date));
	let todayIndex = $derived(week.indexOf(today()));
	let list = $derived(menu ? shopping(menu) : []);
	let preps = $derived(menu ? prepList(menu) : []);
	let chosen = $derived(preps[prep] ?? preps[0]);
	let dish = $derived(editing && menu ? menu.days[editing[0]][editing[1]] : null);

	onMount(() => void load(today()));

	beforeNavigate(({ cancel }) => {
		if (busy || (dirty && !confirm('¿Salir sin guardar el menú?'))) cancel();
	});

	async function load(next: string) {
		if (busy || (dirty && !confirm('¿Cambiar de semana sin guardar?'))) return;
		error = status = '';
		try {
			menu = await getMenu(next);
			date = next;
			editing = null;
			prep = 0;
			servings = undefined;
			dirty = false;
		} catch (e) {
			error = String(e);
		}
	}

	function touch() {
		dirty = true;
		error = status = '';
	}

	function choose(day: number, slot: number, index: number) {
		menu!.days[day][slot] = { ...options(slot)[index], time: menu!.days[day][slot].time };
		if (options(slot)[index].kcal == null) editing = [day, slot];
		touch();
	}

	function copyToWeek(day: number, slot: number) {
		const source = menu!.days[day][slot];
		menu!.days.forEach((d, i) => { if (i !== day) d[slot] = structuredClone($state.snapshot(source)); });
		touch();
		status = slots[slot] + ' copiado a toda la semana';
	}

	function reset() {
		if (!confirm('¿Volver al menú base del nutricionista para esta semana?')) return;
		menu = { ...baseWeek(date), revision: menu!.revision, stock: menu!.stock, bought: menu!.bought };
		editing = null;
		touch();
	}

	async function persist() {
		busy = true;
		error = status = '';
		try {
			const snapshot = $state.snapshot(menu!);
			for (const item of snapshot.days.flat()) {
				item.name = item.name.trim() || 'Otra comida';
				item.ingredients = item.ingredients.filter(i => i.name.trim());
				for (const i of item.ingredients) if (!(Number(i.amount) > 0)) i.amount = null;
				if (!item.kcal) item.kcal = null;
			}
			menu = await saveMenu(snapshot);
			dirty = false;
			status = 'Menú guardado';
		} catch (e) {
			error = String(e);
		} finally {
			busy = false;
		}
	}

	function setStock(key: string, value: number | null) {
		if (value == null || Number.isNaN(value) || value <= 0) delete menu!.stock[key];
		else menu!.stock[key] = value;
		touch();
	}

	function toggleBought(key: string, needed: number, on: boolean) {
		if (on) menu!.bought[key] = needed;
		else delete menu!.bought[key];
		touch();
	}

	function amount(value: number, unit: Unit) {
		if (unit === 'g' && value >= 1000) return num(value / 1000) + ' kg';
		if (unit === 'ml' && value >= 1000) return num(value / 1000) + ' l';
		if (unit === 'u') return num(value) + (value === 1 ? ' unidad' : ' unidades');
		if (unit === 'porción') return num(value) + (value === 1 ? ' porción' : ' porciones');
		return num(Math.round(value)) + ' ' + unit;
	}

	async function copyList() {
		const text = list.filter(i => i.left > 0 || i.missing).map(i =>
			'- ' + i.name + (i.left > 0 ? ': ' + amount(i.left, i.unit) : '') + (i.missing ? ' (cantidad a definir)' : '')
		).join('\n');
		await navigator.clipboard.writeText('Compras semana del ' + formatDate(week[0]) + '\n' + text);
		status = 'Lista copiada';
	}
</script>

<div class="tracker max-w-5xl">
	<header class="flex items-center flex-wrap justify-between gap-3 mb-5">
		<div>
			<h2 class="text-2xl font-bold">Menú semanal</h2>
			<p class="muted">Semana del {formatDate(week[0])} al {formatDate(week[6])}</p>
		</div>
		<div class="flex gap-2 items-center">
			<button class="secondary" aria-label="Semana anterior" onclick={() => load(shiftDate(week[0], -7))}>‹</button>
			<button class="secondary" onclick={() => load(today())}>Esta semana</button>
			<button class="secondary" aria-label="Semana siguiente" onclick={() => load(shiftDate(week[0], 7))}>›</button>
		</div>
	</header>

	{#if menu}
		{#if todayIndex >= 0 && tab === 'week'}
			{@const day = menu.days[todayIndex]}
			{@const total = plannedKcal(day)}
			<section class="panel mb-4">
				<div class="flex justify-between items-baseline flex-wrap gap-2">
					<h3>Hoy · {weekdays[todayIndex]}</h3>
					<span class="text-accent">{total ? num(total) + ' kcal planificadas' : 'Completá las kcal de las comidas nuevas'}</span>
				</div>
				<div class="today">
					{#each day as item, slot}
						<div>
							<span class="muted">{item.time} · {slots[slot]}</span>
							<strong>{item.name}</strong>
							<span class="muted small">{ingredients(item) || 'Sin ingredientes cargados'}</span>
							<span class="small">{item.kcal ? num(item.kcal) + ' kcal' : 'kcal a definir'}</span>
						</div>
					{/each}
				</div>
			</section>
		{/if}

		<div class="tabs" role="tablist">
			{#each tabs as [key, label]}
				<button role="tab" aria-selected={tab === key} onclick={() => tab = key}>{label}</button>
			{/each}
		</div>

		{#if tab === 'week'}
			<div class="panel">
				<div class="overflow-x-auto">
					<table class="grid">
						<thead>
							<tr><th></th>{#each slots as s}<th>{s}</th>{/each}<th>Total</th></tr>
						</thead>
						<tbody>
							{#each menu.days as day, d}
								{@const total = plannedKcal(day)}
								<tr class:current={d === todayIndex}>
									<th scope="row">{weekdays[d]} <span class="muted">{Number(week[d].slice(-2))}</span></th>
									{#each day as item, s}
										{@const choices = options(s)}
										{@const index = choices.findIndex(c => sameDish({ ...c, time: item.time }, item))}
										<td>
											<select aria-label="{slots[s]} del {weekdays[d]}" value={index}
												onchange={e => choose(d, s, Number(e.currentTarget.value))}>
												{#each choices as c, i}<option value={i}>{c.name}</option>{/each}
												{#if index < 0}<option value={-1} disabled>{item.name} (editado)</option>{/if}
											</select>
											<button class="link" aria-pressed={editing?.[0] === d && editing?.[1] === s}
												onclick={() => editing = editing?.[0] === d && editing?.[1] === s ? null : [d, s]}>
												{item.kcal ? num(item.kcal) + ' kcal' : 'kcal ?'} · editar
											</button>
										</td>
									{/each}
									<td class="num" class:text-warning={total != null && (total < 2300 || total > 2400)}>
										{total ? num(total) : '—'}
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
				<p class="muted small mt-2">Objetivo del plan: 2.300 a 2.400 kcal por día. Los días fuera de rango se marcan en amarillo.</p>

				{#if dish && editing}
					{@const [d, s] = editing}
					<fieldset class="editor" disabled={busy} oninput={touch}>
						<legend>{slots[s]} del {weekdays[d]}</legend>
						<div class="flex gap-3 flex-wrap">
							<label class="grow">Plato<input class="w-full mt-1" bind:value={dish.name} /></label>
							<label>kcal<input class="mt-1 short" type="number" min="1" bind:value={dish.kcal} /></label>
							<label>Hora<input class="mt-1" type="time" bind:value={dish.time} /></label>
						</div>
						<h4>Ingredientes</h4>
						{#each dish.ingredients as item, i}
							<div class="flex gap-2 items-center mb-2">
								<input class="grow" aria-label="Ingrediente" bind:value={item.name} />
								<input class="short" type="number" min="0" step="any" placeholder="?" aria-label="Cantidad" bind:value={item.amount} />
								<select aria-label="Unidad" bind:value={item.unit}>
									{#each units as u}<option>{u}</option>{/each}
								</select>
								<button class="link" aria-label="Quitar {item.name}" onclick={() => { dish.ingredients.splice(i, 1); touch(); }}>✕</button>
							</div>
						{/each}
						<div class="flex gap-4 flex-wrap mt-1">
							<button class="link" onclick={() => { dish.ingredients.push({ name: '', amount: null, unit: 'g' }); touch(); }}>+ Agregar ingrediente</button>
							<button class="link" onclick={() => copyToWeek(d, s)}>Usar este {slots[s].toLowerCase()} toda la semana</button>
						</div>
					</fieldset>
				{/if}
			</div>
		{:else if tab === 'shop'}
			<div class="panel">
				<div class="flex justify-between items-center flex-wrap gap-2 mb-3">
					<p class="muted">Cantidades en crudo para los 7 días. Cargá lo que ya tenés en casa y tildá lo que compraste.</p>
					<button class="secondary" onclick={copyList}>Copiar lista</button>
				</div>
				<div class="overflow-x-auto">
					<table class="shop">
						<thead><tr><th>Comprado</th><th>Ingrediente</th><th>Semana</th><th>En casa</th><th>Falta</th></tr></thead>
						<tbody>
							{#each list as item (item.key)}
								<tr class:done={item.left === 0 && !item.missing}>
									<td><input type="checkbox" aria-label="Compré {item.name}" checked={item.key in menu.bought}
										onchange={e => toggleBought(item.key, item.needed, e.currentTarget.checked)} /></td>
									<td>{item.name}{#if item.missing}<span class="text-warning small"> · falta definir cantidad en {item.missing} {item.missing === 1 ? 'comida' : 'comidas'}</span>{/if}</td>
									<td class="num">{item.amount ? amount(item.amount, item.unit) : '—'}</td>
									<td class="num"><input class="short" type="number" min="0" step="any" placeholder="0" aria-label="{item.name} en casa ({item.unit})"
										value={menu.stock[item.key] ?? ''} onchange={e => setStock(item.key, e.currentTarget.valueAsNumber)} /> <span class="muted small">{item.unit}</span></td>
									<td class="num"><strong>{item.left ? amount(item.left, item.unit) : item.missing && !item.amount ? 'a definir' : '✓'}</strong></td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</div>
		{:else if chosen}
			{@const count = servings ?? chosen.count}
			<div class="panel">
				<p class="muted mb-3">Elegí un plato y cuántas porciones vas a cocinar juntas. Las cantidades son en crudo; el cocido es una estimación.</p>
				<div class="flex gap-3 flex-wrap items-end mb-4">
					<label>Plato
						<select class="mt-1 block" bind:value={prep} onchange={() => servings = undefined}>
							{#each preps as p, i}<option value={i}>{p.dish.name} · {p.count} en la semana</option>{/each}
						</select>
					</label>
					<label>Porciones<input class="mt-1 block short" type="number" min="1" max="30" placeholder={String(chosen.count)} bind:value={servings} /></label>
				</div>
				<table class="shop">
					<thead><tr><th>Ingrediente</th><th>Por porción</th><th>Total en crudo</th><th>Cocido aprox.</th></tr></thead>
					<tbody>
						{#each chosen.dish.ingredients as item}
							{@const factor = cookedFactor[item.name.trim().toLowerCase()]}
							<tr>
								<td>{item.name}</td>
								<td class="num">{item.amount != null ? amount(item.amount, item.unit) : 'a definir'}</td>
								<td class="num"><strong>{item.amount != null ? amount(item.amount * count, item.unit) : '—'}</strong></td>
								<td class="num">{item.amount != null && factor ? amount(item.amount * count * factor, item.unit) + ' · ' + amount(item.amount * factor, item.unit) + ' c/u' : '—'}</td>
							</tr>
						{/each}
					</tbody>
				</table>
				<p class="muted small mt-3">
					Para repartir: pesá todo lo cocido y dividilo por {count}. Los factores de cocción son aproximados
					(arroz ×2,7, pollo ×0,75, merluza ×0,8); si tu nutricionista te dio cantidades en cocido, usá esas.
				</p>
			</div>
		{/if}

		<div class="flex gap-3 items-center flex-wrap mt-4">
			<button class="primary" disabled={!dirty || busy} onclick={persist}>{busy ? 'Guardando…' : 'Guardar menú'}</button>
			<span role="status" class="muted">{dirty ? 'Cambios sin guardar' : status || (menu.revision ? '' : 'Menú base sin guardar')}</span>
			<button class="ml-auto link muted" onclick={reset}>Volver al menú base</button>
		</div>
	{:else if !error}
		<p>Cargando…</p>
	{/if}
	{#if error}<div role="alert" class="mt-3 text-red-400">{error}</div>{/if}
</div>

<style>
	h3 { font-weight: 600; font-size: 16px; }
	h4 { font-weight: 600; margin: 14px 0 8px; }
	.muted { color: var(--color-text-secondary); }
	.small { font-size: 12px; }
	.today { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 200px), 1fr)); gap: 16px; margin-top: 12px; }
	.today div { display: flex; flex-direction: column; gap: 3px; }
	.tabs { display: flex; gap: 4px; margin-bottom: 12px; }
	.tabs button { padding: 7px 14px; border-radius: 7px; color: var(--color-text-secondary); }
	.tabs button:hover { background: var(--color-bg-hover); }
	.tabs button[aria-selected=true] { background: var(--color-accent-muted); color: white; }
	table { width: 100%; border-collapse: collapse; }
	th, td { padding: 8px 6px; border-bottom: 1px solid var(--color-border); text-align: left; vertical-align: top; }
	thead th { font-weight: 400; color: var(--color-text-secondary); font-size: 12px; }
	tbody th { font-weight: 600; white-space: nowrap; }
	.grid select { width: 100%; min-width: 130px; padding: 5px 6px; font-size: 13px; }
	.grid .current th { color: var(--color-accent); }
	.num { text-align: right; white-space: nowrap; }
	.link { color: var(--color-accent); font-size: 12px; margin-top: 4px; }
	.link[aria-pressed=true] { text-decoration: underline; }
	.editor { border-top: 1px solid var(--color-border); margin-top: 16px; padding-top: 12px; }
	.editor legend { font-weight: 600; font-size: 15px; padding-top: 12px; }
	.short { width: 82px; text-align: right; }
	.grow { flex: 1; min-width: 160px; }
	.shop .done td { color: var(--color-text-muted); }
	.shop .done td:nth-child(2) { text-decoration: line-through; }
</style>
