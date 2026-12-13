<script lang="ts">
	import Trend from '$lib/Trend.svelte';
	import { withCheckups, num } from '$lib/plan';
	import { listPlan, listWeights, createWeight, updateWeight, deleteWeight, getSettings } from '$lib/api';
	import { today, formatDate } from '$lib/utils';
	import type { WeightEntry, AppSettings, PlanRecord } from '$lib/types';

	let entries = $state<WeightEntry[]>([]);
	let records = $state<PlanRecord[]>([]);
	let combined = $derived(withCheckups(entries, records));
	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let settings = $state<AppSettings>({});

	let date = $state(today());
	let weightKg = $state<number | undefined>(undefined);
	let notes = $state('');
	let submitting = $state(false);

	let editingId = $state<number | null>(null);
	let editWeight = $state(0);
	let editDate = $state('');
	let editNotes = $state('');
	let editError = $state('');

	let confirmDeleteId = $state<number | null>(null);

	$effect(() => {
		let cancelled = false;
		(async () => {
			try {
				const [w, s, plan] = await Promise.all([listWeights(), getSettings(), listPlan()]);
				if (cancelled) return;
				entries = w;
				records = plan;
				settings = s;
			} catch (e) {
				if (cancelled) return;
				loadError = e instanceof Error ? e.message : String(e);
				console.error('Failed to load weight page data:', e);
			} finally {
				if (!cancelled) loading = false;
			}
		})();
		return () => { cancelled = true; };
	});

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (!weightKg || weightKg <= 0) return;
		submitting = true;
		try {
			const entry = await createWeight({ weight_kg: weightKg, date, notes: notes || undefined });
			entries = [entry, ...entries];
			weightKg = undefined;
			notes = '';
			date = today();
		} finally {
			submitting = false;
		}
	}

	function startEdit(entry: WeightEntry) {
		editingId = entry.id!;
		editWeight = entry.weight_kg;
		editDate = entry.date;
		editNotes = entry.notes ?? '';
		editError = '';
	}

	function cancelEdit() {
		editingId = null;
		editError = '';
	}

	async function saveEdit(id: number) {
		if (!editWeight || editWeight <= 0) {
			editError = 'El peso debe ser mayor a 0.';
			return;
		}
		editError = '';
		const updated = await updateWeight(id, {
			weight_kg: editWeight,
			date: editDate,
			notes: editNotes || undefined
		});
		entries = entries.map(e => e.id === id ? updated : e);
		editingId = null;
	}

	function requestDelete(id: number) {
		confirmDeleteId = id;
	}

	async function confirmDelete(id: number) {
		confirmDeleteId = null;
		await deleteWeight(id);
		entries = entries.filter(e => e.id !== id);
	}
</script>

<div class="max-w-3xl">
	<h2 class="text-2xl font-bold mb-6">Registro de Peso</h2>

	<form onsubmit={handleSubmit} class="bg-bg-secondary rounded-lg p-5 border border-border mb-6">
		<div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
			<div>
				<label for="date" class="block text-sm text-text-muted mb-1">Fecha</label>
				<input id="date" type="date" required max={today()} bind:value={date} class="w-full bg-bg-tertiary border border-border rounded px-3 py-2 text-sm text-text-primary focus:outline-none focus:border-accent" />
			</div>
			<div>
				<label for="weight" class="block text-sm text-text-muted mb-1">Peso (kg)</label>
				<input id="weight" type="number" step="0.1" min="0" bind:value={weightKg} placeholder="75.0" class="w-full bg-bg-tertiary border border-border rounded px-3 py-2 text-sm text-text-primary focus:outline-none focus:border-accent" />
			</div>
			<div>
				<label for="notes" class="block text-sm text-text-muted mb-1">Notas (opcional)</label>
				<input id="notes" type="text" bind:value={notes} placeholder="Después del desayuno..." class="w-full bg-bg-tertiary border border-border rounded px-3 py-2 text-sm text-text-primary focus:outline-none focus:border-accent" />
			</div>
		</div>
		<button type="submit" disabled={submitting || !weightKg} class="mt-4 bg-accent hover:bg-accent-hover text-white px-4 py-2 rounded text-sm font-medium disabled:opacity-50 transition-colors">
			{submitting ? 'Guardando...' : 'Registrar Peso'}
		</button>
	</form>

	{#if combined.length}
		<div class="bg-bg-secondary rounded-lg p-5 border border-border mb-6">
			<h3 class="text-sm text-text-secondary">Evolución del peso</h3>
			<Trend points={combined.map(w => ({ date: w.date, value: w.weight_kg }))} label="Peso" unit="kg" goal={settings.weight_goal} />
		</div>
	{/if}

	{#if loading}
		<p class="text-text-muted text-sm">Cargando...</p>
	{:else if loadError}
		<p class="text-sm text-danger">Error al cargar: {loadError}</p>
	{:else if combined.length === 0}
		<p class="text-text-muted text-sm text-center py-8">No hay registros de peso aún. ¡Registrá tu primer peso arriba!</p>
	{:else}
		<div class="space-y-2">
			{#each combined as entry (entry.id ?? entry.date)}
				{#if entry.checkup}
					<div class="bg-bg-secondary rounded-lg px-5 py-3 border border-border flex flex-wrap items-center gap-3">
						<span class="text-sm text-text-secondary w-28">{formatDate(entry.date)}</span>
						<span class="text-lg font-semibold">{num(entry.weight_kg)} kg</span>
						<a class="ml-auto text-sm text-accent" href="/checkups?date={entry.date}">Ver control</a>
					</div>
				{:else if editingId === entry.id}
					<div class="bg-bg-secondary rounded-lg px-5 py-3 border border-accent">
						<div class="flex items-center gap-3">
							<input type="date" bind:value={editDate} class="bg-bg-tertiary border border-border rounded px-2 py-1 text-sm text-text-primary w-36" />
							<input type="number" step="0.1" min="0.1" bind:value={editWeight} class="bg-bg-tertiary border border-border rounded px-2 py-1 text-sm text-text-primary w-24" />
							<input type="text" bind:value={editNotes} placeholder="Notas..." class="bg-bg-tertiary border border-border rounded px-2 py-1 text-sm text-text-primary flex-1" />
							<button onclick={() => saveEdit(entry.id!)} class="text-accent text-sm font-medium">Guardar</button>
							<button onclick={cancelEdit} class="text-text-muted text-sm">Cancelar</button>
						</div>
						{#if editError}
							<p class="text-xs text-danger mt-2">{editError}</p>
						{/if}
					</div>
				{:else}
					<div class="bg-bg-secondary rounded-lg px-5 py-3 border border-border flex items-center justify-between">
						<div class="flex items-center gap-6">
							<span class="text-sm text-text-muted w-28">{formatDate(entry.date)}</span>
							<span class="text-lg font-semibold">{num(entry.weight_kg)} kg</span>
							{#if entry.notes}
								<span class="text-sm text-text-secondary">{entry.notes}</span>
							{/if}
						</div>
						<div class="flex items-center gap-3">
							<button onclick={() => startEdit(entry)} class="text-text-muted hover:text-accent text-sm transition-colors">Editar</button>
							{#if confirmDeleteId === entry.id}
								<span class="text-sm text-danger">¿Eliminar?</span>
								<button onclick={() => confirmDelete(entry.id!)} class="text-danger text-sm font-medium">Sí</button>
								<button onclick={() => (confirmDeleteId = null)} class="text-text-muted text-sm">No</button>
							{:else}
								<button onclick={() => requestDelete(entry.id!)} class="text-text-muted hover:text-danger text-sm transition-colors">Eliminar</button>
							{/if}
						</div>
					</div>
				{/if}
			{/each}
		</div>
	{/if}
</div>
