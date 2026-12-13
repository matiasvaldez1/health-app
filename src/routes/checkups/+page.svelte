<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/stores';
	import { beforeNavigate } from '$app/navigation';
	import { listPlan, savePlan, deletePlan, getSettings, saveSettings, checkupDraft, type CheckupDraft } from '$lib/api';
	import { foldSum, groups, metrics, num } from '$lib/plan';
	import type { Checkup } from '$lib/types';
	import { formatDate, today } from '$lib/utils';
	import Trend from '$lib/Trend.svelte';
	import { saveReport } from '$lib/report';

	let controls = $state<Checkup[]>([]);
	let selected = $state('');
	let editing = $state(false);
	let draft = $state<Checkup | null>(null);
	let goal = $state<number>();
	let pending = $state<CheckupDraft | null>(null);
	let reviewing = $state(false);
	let applyGoal = $state(false);
	let metric = $state('weight_kg');
	let busy = $state(false);
	let loading = $state(true);
	let removing = $state(false);
	let dirty = $state(false);
	let error = $state('');
	let status = $state('');
	let reporting = $state(false);
	let current = $derived(controls.find(c => c.date === selected));
	let baseline = $derived(controls[controls.length - 1]);
	let duplicate = $derived(draft && !editing && controls.some(c => c.date === draft?.date));
	let sum = $derived(draft && foldSum(draft.measurements));
	let active = $derived(metrics.find(([key]) => key === metric)!);
	let points = $derived(controls.flatMap(c => {
		const value = c.measurements[metric];
		return value != null ? [{ date: c.date, value }] : [];
	}));

	onMount(() => {
		Promise.all([listPlan(), getSettings()]).then(([records, settings]) => {
			controls = records.filter(r => r.kind === 'checkup');
			selected = controls.find(c => c.date === $page.url.searchParams.get('date'))?.date ?? controls[0]?.date ?? '';
			goal = settings.weight_goal;
			loading = false;
			checkupDraft().then(data => {
				if (data && !controls.some(c => c.date === data.control.date)) pending = data;
			}).catch(e => error = String(e));
		}).catch(e => error = String(e));
	});

	beforeNavigate(({ cancel }) => {
		if (busy || (dirty && !confirm('¿Salir sin guardar el control?'))) cancel();
	});

	function start(control?: Checkup, review = false) {
		reviewing = review;
		applyGoal = false;
		editing = !!control && !review;
		draft = control ? { ...control, measurements: { ...control.measurements } }
			: { kind: 'checkup', date: today(), measurements: {} };
		error = status = '';
		dirty = removing = false;
	}

	async function save() {
		if (!draft || duplicate || busy) return;
		busy = true;
		error = '';
		try {
			const measurements = { ...draft.measurements };
			if (sum != null) measurements.folds_mm = sum;
			const saved = await savePlan({ ...draft, measurements });
			controls = [saved, ...controls.filter(c => c.date !== saved.date)].sort((a, b) => b.date.localeCompare(a.date));
			selected = saved.date;
			draft = null;
			dirty = false;
			status = 'Control guardado';
			if (reviewing && applyGoal && pending?.personal_goal) {
				try {
					await saveSettings({ weight_goal: pending.personal_goal });
					goal = pending.personal_goal;
					status = 'Control y meta personal guardados';
				} catch (e) {
					error = 'El control se guardó. No se pudo cambiar la meta en Configuración. ' + String(e);
				}
			}
			if (pending?.control.date === saved.date) pending = null;
		} catch (e) {
			error = String(e);
		} finally {
			busy = false;
		}
	}

	async function remove() {
		busy = true;
		error = status = '';
		try {
			await deletePlan('checkup', selected);
			controls = controls.filter(c => c.date !== selected);
			selected = controls[0]?.date ?? '';
			removing = false;
			status = 'Control eliminado';
		} catch (e) {
			error = String(e);
		} finally {
			busy = false;
		}
	}

	function change(first: number | undefined, last: number | undefined, unit: string) {
		if (first == null || last == null) return '—';
		const diff = Number((last - first).toFixed(2));
		return (diff > 0 ? '+' : '') + num(diff) + ' ' + (unit === '%' ? 'pp' : unit);
	}
</script>

<div class="tracker max-w-4xl">
	<header class="flex flex-wrap items-center justify-between mb-5 gap-3">
		<h2 class="text-2xl font-bold">{draft ? editing ? 'Editar control' : reviewing ? 'Revisar control' : 'Nuevo control' : 'Controles'}</h2>
		{#if !draft && !loading}
			<div class="flex gap-2">
				<button class="secondary" disabled={reporting} title="Resumen desde el último control para llevar a la consulta"
					onclick={() => { reporting = true; error = status = ''; saveReport().then(path => status = 'Informe guardado en ' + path)
						.catch(e => error = String(e)).finally(() => reporting = false); }}>
					{reporting ? 'Generando…' : 'Informe para la consulta'}
				</button>
				<button class={pending ? "secondary" : "primary"} disabled={busy} onclick={() => start()}>+ Nuevo control</button>
			</div>
		{/if}
	</header>
	{#if !draft && pending}
		<div class="panel flex items-center gap-3 flex-wrap justify-between mb-4">
			<span>Tenés un control del {formatDate(pending.control.date)} listo para revisar.</span>
			<button class="primary" onclick={() => start(pending!.control, true)}>Revisar control</button>
		</div>
	{/if}
	{#if loading}
		{#if !error}<p>Cargando…</p>{/if}
	{:else if draft}
		<form class="panel" onsubmit={e => { e.preventDefault(); void save(); }} oninput={() => dirty = true}>
			<fieldset disabled={busy}>
				<label class="flex items-center gap-3">Fecha del control
					<input type="date" required disabled={editing} max={today()} bind:value={draft.date} />
				</label>
				{#if duplicate}<p class="text-warning mt-2">Ya tenés un control ese día. Elegí otra fecha o editá el existente.</p>{/if}
				<p class="text-text-secondary mt-3">Completá solo los datos del informe. El peso también se verá en tu historial.</p>
				{#each groups as [title, fields], i}
					<details open={i === 0} class="mt-4 border-t border-border pt-3">
						<summary class="font-semibold">{title}</summary>
						<div class="grid gap-4 mt-4 grid-cols-2 lg:grid-cols-3">
							{#each fields as [key, label, unit]}
								<label class="text-text-secondary">{label} {unit ? '(' + unit + ')' : ''}
									{#if key === 'folds_mm' && sum != null}
										<output class="block text-accent mt-2">{num(sum)} mm · calculado</output>
									{:else}
										<input class="w-full mt-1" type="number" min="0.01" max={unit === '%' ? 100 : undefined}
											step="0.01" bind:value={draft.measurements[key]} />
									{/if}
								</label>
							{/each}
						</div>
						{#if i === 2}<p class="mt-2 text-text-secondary">Al completar los ocho pliegues se calcula la suma automáticamente.</p>{/if}
					</details>
				{/each}
				<label class="block mt-5">Notas de la consulta
					<textarea rows="2" class="w-full mt-1" bind:value={draft.notes}></textarea>
				</label>
				{#if reviewing && pending?.personal_goal && pending.personal_goal !== goal}
					<label class="flex gap-2 items-center mt-3">
						<input type="checkbox" bind:checked={applyGoal} />
						Usar {num(pending.personal_goal)} kg como meta personal{goal ? ' en lugar de ' + num(goal) + ' kg' : ''}
					</label>
				{/if}
				<div class="flex gap-3 mt-4">
					<button type="submit" class="primary" disabled={busy || duplicate}>{busy ? 'Guardando…' : 'Guardar control'}</button>
					<button type="button" class="secondary" onclick={() => { draft = null; dirty = false; error = ''; }}>Cancelar</button>
				</div>
			</fieldset>
		</form>
	{:else if current}
		{@const compare = selected !== baseline.date}
		<div class="panel mb-4">
			<div class="flex justify-between items-center gap-2 flex-wrap">
				<h3 class="font-semibold text-base">Evolución entre consultas</h3>
				<select aria-label="Indicador del gráfico" bind:value={metric} class="max-w-full">
					{#each metrics as [key, name]}
						<option value={key}>{name}</option>
					{/each}
				</select>
			</div>
			<Trend {points} label={active[1]} unit={active[2]} goal={metric === 'weight_kg' ? goal : undefined} />
		</div>
		<div class="panel">
			<div class="flex gap-3 flex-wrap items-center mb-4">
				<label class="flex items-center flex-wrap gap-3 font-medium">Control
					<select bind:value={selected} disabled={busy} onchange={() => { removing = false; status = error = ''; }}>
						{#each controls as c}<option value={c.date}>{formatDate(c.date)}</option>{/each}
					</select>
				</label>
				<button class="ml-auto text-accent" disabled={busy} onclick={() => start(current)}>Editar</button>
				{#if removing}
					<button class="text-red-400" disabled={busy} onclick={remove}>Confirmar eliminación</button>
					<button onclick={() => removing = false}>Cancelar</button>
				{:else}
					<button class="text-text-secondary" onclick={() => removing = true}>Eliminar</button>
				{/if}
			</div>
			{#if compare}
				<p class="text-text-secondary">Cambios desde el primer control del {formatDate(baseline.date)}. Los porcentajes se comparan en puntos porcentuales (pp).</p>
			{/if}
			{#each groups as [title, fields], i}
				{@const visible = fields.filter(([key]) => i === 0 || current?.measurements[key] != null || baseline.measurements[key] != null)}
				{#if visible.length}
					<details open={i === 0} class="mt-4">
						<summary class="font-semibold">{title}</summary>
						<div class="overflow-x-auto">
							<table class="text-right w-full mt-1">
								<thead><tr>
									<th>Medición</th>
									{#if compare}<th>Inicial</th>{/if}
									<th>{compare ? 'Control' : 'Inicial'}</th>
									{#if compare}<th>Cambio</th>{/if}
								</tr></thead>
								<tbody>
									{#each visible as [key, name, unit]}
										{@const first = baseline.measurements[key]}
										{@const value = current.measurements[key]}
										<tr>
											<td><button class:text-accent={metric === key} class="hover:underline text-left"
												onclick={() => metric = key} title="Ver evolución">{name}</button></td>
											{#if compare}<td>{first != null ? num(first) + ' ' + unit : '—'}</td>{/if}
											<td class="font-semibold">{value != null ? num(value) + ' ' + unit : '—'}</td>
											{#if compare}<td>{change(first, value, unit)}</td>{/if}
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</details>
				{/if}
			{/each}
			{#if current.notes}<p class="mt-4 whitespace-pre-wrap break-words">{current.notes}</p>{/if}
			<p class="text-text-secondary mt-4 text-xs">La masa grasa y el tejido adiposo corresponden a modelos distintos. Los valores son estimaciones del informe.</p>
		</div>
	{:else if !pending}
		<p class="panel">Cargá tu primer control para tener una referencia de peso, cintura, grasa y músculo.</p>
	{/if}
	{#if error}<p class="text-red-400 mt-3" role="alert">{error}</p>{/if}
	{#if status}<p class="text-accent mt-3" role="status">{status}</p>{/if}
</div>

<style>
	th, td { padding: 9px 6px; border-bottom: 1px solid var(--color-border); }
	th { font-size: 12px; font-weight: 400; color: var(--color-text-secondary); }
	th:first-child, td:first-child { text-align: left; padding-left: 0; }
	td:not(:first-child) { white-space: nowrap; }
</style>
