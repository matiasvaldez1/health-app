<script lang="ts">
	import { getSettings, saveSettings, exportData } from '$lib/api';

	// Keep MODEL_DISPLAY in sync with src-tauri/src/claude.rs::MODEL_DISPLAY
	const MODEL_DISPLAY = 'Claude Sonnet 4 (snapshot 2025-05-14)';
	const ANTHROPIC_CONSOLE_URL = 'https://console.anthropic.com/';

	async function openExternal(url: string) {
		try {
			const { open } = await import('@tauri-apps/plugin-shell');
			await open(url);
		} catch {
			window.open(url, '_blank', 'noopener');
		}
	}

	let apiKey = $state('');
	let maskedKey = $state('');
	let weightGoal = $state<number | undefined>(undefined);
	let saving = $state(false);
	let saved = $state(false);
	let goalError = $state('');
	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let exporting = $state<'json' | 'csv' | null>(null);
	let savedTimer: ReturnType<typeof setTimeout> | null = null;

	function flashSaved() {
		saved = true;
		if (savedTimer) clearTimeout(savedTimer);
		savedTimer = setTimeout(() => { saved = false; savedTimer = null; }, 3000);
	}

	$effect(() => {
		let cancelled = false;
		(async () => {
			try {
				const settings = await getSettings();
				if (cancelled) return;
				maskedKey = settings.api_key ?? '';
				weightGoal = settings.weight_goal ?? undefined;
			} catch (e) {
				if (cancelled) return;
				loadError = e instanceof Error ? e.message : String(e);
				console.error('Failed to load settings page data:', e);
			} finally {
				if (!cancelled) loading = false;
			}
		})();
		return () => {
			cancelled = true;
			if (savedTimer) clearTimeout(savedTimer);
		};
	});

	async function handleSaveApiKey() {
		if (!apiKey.trim()) return;
		if (maskedKey && !confirm('Ya hay una clave guardada. ¿Querés reemplazarla?')) return;
		saving = true;
		saved = false;
		try {
			await saveSettings({ api_key: apiKey.trim(), weight_goal: weightGoal });
			maskedKey = apiKey.length > 8 ? `${apiKey.slice(0, 4)}...${apiKey.slice(-4)}` : apiKey;
			apiKey = '';
			flashSaved();
		} finally {
			saving = false;
		}
	}

	async function handleSaveGoal() {
		if (weightGoal !== undefined && (!Number.isFinite(weightGoal) || weightGoal <= 0)) {
			goalError = 'La meta debe ser un número mayor a 0.';
			return;
		}
		goalError = '';
		saving = true;
		try {
			await saveSettings({ weight_goal: weightGoal || undefined });
			flashSaved();
		} finally {
			saving = false;
		}
	}

	async function handleExportJSON() {
		exporting = 'json';
		try {
			const data = await exportData();
			const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
			downloadBlob(blob, 'health-tracker-export.json');
		} finally {
			exporting = null;
		}
	}

	function csvCell(v: string | number | undefined | null): string {
		if (v === undefined || v === null) return '';
		return `"${String(v).replace(/"/g, '""')}"`;
	}

	function csvRow(cells: Array<string | number | undefined | null>): string {
		return cells.map(csvCell).join(',') + '\n';
	}

	async function handleExportCSV() {
		exporting = 'csv';
		try {
			const data = await exportData();
			let csv = '';

			csv += '--- PESO ---\n';
			csv += csvRow(['Fecha', 'Peso (kg)', 'Notas']);
			for (const w of data.weights) csv += csvRow([w.date, w.weight_kg, w.notes ?? '']);

			csv += '\n--- MEDITACION ---\n';
			csv += csvRow(['Fecha', 'Hora', 'Duracion (min)', 'Notas']);
			for (const m of data.meditations) csv += csvRow([m.date, m.time, m.duration_min, m.notes ?? '']);

			csv += '\n--- ESTADO DE ANIMO ---\n';
			csv += csvRow(['Fecha', 'Animo', 'Contenido']);
			for (const f of data.feelings) csv += csvRow([f.date, f.mood_score ?? '', f.content]);

			const blob = new Blob([csv], { type: 'text/csv' });
			downloadBlob(blob, 'health-tracker-export.csv');
		} finally {
			exporting = null;
		}
	}

	function downloadBlob(blob: Blob, filename: string) {
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = filename;
		a.click();
		URL.revokeObjectURL(url);
	}
</script>

<div class="max-w-xl">
	<h2 class="text-2xl font-bold mb-6">Configuración</h2>

	{#if loading}
		<p class="text-text-muted text-sm">Cargando...</p>
	{:else if loadError}
		<p class="text-sm text-danger">Error al cargar: {loadError}</p>
	{:else}
		<!-- API Key -->
		<div class="bg-bg-secondary rounded-lg p-5 border border-border mb-4">
			<h3 class="text-sm font-medium text-text-primary mb-4">Clave de API de Claude</h3>
			<p class="text-xs text-text-muted mb-2">Requerida para los tips de salud con IA. Se guarda en el keychain de tu sistema, no en disco.</p>
			<p class="text-xs text-text-muted mb-4">
				¿No tenés clave? Conseguila en
				<button type="button" onclick={() => openExternal(ANTHROPIC_CONSOLE_URL)} class="text-accent hover:text-accent-hover underline underline-offset-2">console.anthropic.com</button>.
				El costo por generar tips suele ser de centavos de dólar.
			</p>
			{#if maskedKey}
				<div class="flex items-center gap-2 mb-4">
					<span class="text-sm text-text-secondary">Clave actual:</span>
					<code class="text-sm bg-bg-tertiary px-2 py-0.5 rounded text-accent">{maskedKey}</code>
				</div>
			{/if}
			<form onsubmit={handleSaveApiKey} class="flex gap-3">
				<input type="password" bind:value={apiKey} placeholder="sk-ant-..." class="flex-1 bg-bg-tertiary border border-border rounded px-3 py-2 text-sm text-text-primary focus:outline-none focus:border-accent" />
				<button type="submit" disabled={saving || !apiKey.trim()} class="bg-accent hover:bg-accent-hover text-white px-4 py-2 rounded text-sm font-medium disabled:opacity-50 transition-colors">
					{saving ? 'Guardando...' : 'Guardar'}
				</button>
			</form>
			{#if saved}
				<p class="text-sm text-accent mt-2">Clave guardada correctamente.</p>
			{/if}
		</div>

		<!-- Weight Goal -->
		<div class="bg-bg-secondary rounded-lg p-5 border border-border mb-4">
			<h3 class="text-sm font-medium text-text-primary mb-4">Meta de peso</h3>
			<div class="flex gap-3 items-end">
				<div class="flex-1">
					<label for="goal" class="block text-xs text-text-muted mb-1">Objetivo (kg)</label>
					<input id="goal" type="number" step="0.1" min="0.1" bind:value={weightGoal} placeholder="75.0" class="w-full bg-bg-tertiary border border-border rounded px-3 py-2 text-sm text-text-primary focus:outline-none focus:border-accent" />
				</div>
				<button onclick={handleSaveGoal} disabled={saving} class="bg-accent hover:bg-accent-hover text-white px-4 py-2 rounded text-sm font-medium disabled:opacity-50 transition-colors">
					Guardar meta
				</button>
			</div>
			{#if goalError}
				<p class="text-xs text-danger mt-2">{goalError}</p>
			{/if}
		</div>

		<!-- Export -->
		<div class="bg-bg-secondary rounded-lg p-5 border border-border mb-4">
			<h3 class="text-sm font-medium text-text-primary mb-4">Exportar datos</h3>
			<p class="text-xs text-text-muted mb-4">Descargá todos tus datos de peso, meditación y estado de ánimo.</p>
			<div class="flex gap-3">
				<button onclick={handleExportJSON} disabled={exporting !== null} class="bg-bg-tertiary hover:bg-bg-hover text-text-primary px-4 py-2 rounded text-sm font-medium border border-border transition-colors disabled:opacity-50">
					{exporting === 'json' ? 'Exportando...' : 'Exportar JSON'}
				</button>
				<button onclick={handleExportCSV} disabled={exporting !== null} class="bg-bg-tertiary hover:bg-bg-hover text-text-primary px-4 py-2 rounded text-sm font-medium border border-border transition-colors disabled:opacity-50">
					{exporting === 'csv' ? 'Exportando...' : 'Exportar CSV'}
				</button>
			</div>
		</div>

		<!-- About -->
		<div class="bg-bg-secondary rounded-lg p-5 border border-border">
			<h3 class="text-sm font-medium text-text-primary mb-2">Acerca de</h3>
			<p class="text-xs text-text-muted">Health Tracker v0.1.0</p>
			<p class="text-xs text-text-muted mt-1">Los datos se guardan localmente en tu máquina.</p>
			<p class="text-xs text-text-muted mt-1">Modelo de IA: <code class="text-accent">{MODEL_DISPLAY}</code></p>
			<p class="text-xs text-text-muted mt-1">Acceso por navegador: <code class="text-accent">http://localhost:3333</code></p>
			<p class="text-xs text-text-muted mt-3 italic">Esta app es una herramienta de seguimiento personal. No reemplaza el consejo médico profesional.</p>
		</div>
	{/if}
</div>
