<script lang="ts">
	import { getLatestTip, generateTips, checkTipsStale, hasApiKey } from '$lib/api';
	import type { AiTip } from '$lib/types';

	let tip = $state<AiTip | null>(null);
	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let generating = $state(false);
	let error = $state('');
	let isStale = $state(false);
	let hasKey = $state(false);
	let slowGenerate = $state(false);
	let slowTimer: ReturnType<typeof setTimeout> | null = null;
	let cooldownSeconds = $state(0);
	let cooldownInterval: ReturnType<typeof setInterval> | null = null;

	function startCooldown(total: number) {
		cooldownSeconds = total;
		if (cooldownInterval) clearInterval(cooldownInterval);
		cooldownInterval = setInterval(() => {
			cooldownSeconds--;
			if (cooldownSeconds <= 0) {
				if (cooldownInterval) { clearInterval(cooldownInterval); cooldownInterval = null; }
				cooldownSeconds = 0;
			}
		}, 1000);
	}

	let tipBlocks = $derived.by(() => {
		const raw = tip?.response?.trim();
		if (!raw) return [];
		const blocks = raw.split(/\n\s*-{3,}\s*\n/).map(b => b.trim()).filter(Boolean);
		return blocks.map(block => {
			const lines = block.split('\n');
			const title = (lines[0] ?? '').trim();
			const body = lines.slice(1).join('\n').trim();
			return { title, body };
		});
	});

	$effect(() => {
		let cancelled = false;
		(async () => {
			try {
				const [t, stale, key] = await Promise.all([getLatestTip(), checkTipsStale(), hasApiKey()]);
				if (cancelled) return;
				tip = t;
				isStale = stale;
				hasKey = key;
			} catch (e) {
				if (cancelled) return;
				loadError = e instanceof Error ? e.message : String(e);
				console.error('Failed to load tips page data:', e);
			} finally {
				if (!cancelled) loading = false;
			}
		})();

		const onVisible = async () => {
			if (document.visibilityState !== 'visible') return;
			try { isStale = await checkTipsStale(); } catch { /* ignore */ }
		};
		document.addEventListener('visibilitychange', onVisible);

		return () => {
			cancelled = true;
			document.removeEventListener('visibilitychange', onVisible);
			if (slowTimer) clearTimeout(slowTimer);
			if (cooldownInterval) clearInterval(cooldownInterval);
		};
	});

	async function handleGenerate() {
		generating = true;
		slowGenerate = false;
		error = '';
		if (slowTimer) clearTimeout(slowTimer);
		slowTimer = setTimeout(() => { slowGenerate = true; }, 30_000);
		try {
			tip = await generateTips();
			isStale = false;
			startCooldown(30);
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			if (slowTimer) { clearTimeout(slowTimer); slowTimer = null; }
			slowGenerate = false;
			generating = false;
		}
	}
</script>

<div class="max-w-3xl">
	<h2 class="text-2xl font-bold mb-6">Tips de Salud con IA</h2>

	{#if loading}
		<p class="text-text-muted text-sm">Cargando...</p>
	{:else if loadError}
		<p class="text-sm text-danger">Error al cargar: {loadError}</p>
	{:else}
		{#if !hasKey}
			<div class="bg-bg-secondary rounded-lg p-6 border border-border text-center">
				<p class="text-text-secondary mb-3">Necesitás configurar tu clave de API de Claude primero.</p>
				<a href="/settings" class="text-accent hover:text-accent-hover text-sm font-medium">
					Ir a Configuración
				</a>
			</div>
		{:else}
			<div class="flex items-center gap-4 mb-6">
				<button
					onclick={handleGenerate}
					disabled={generating || cooldownSeconds > 0}
					class="bg-accent hover:bg-accent-hover text-white px-4 py-2 rounded text-sm font-medium disabled:opacity-50 transition-colors"
				>
					{#if generating}
						Generando...
					{:else if cooldownSeconds > 0}
						Esperá {cooldownSeconds}s
					{:else if isStale}
						Generar Nuevos Tips
					{:else}
						Actualizar Tips
					{/if}
				</button>
				{#if slowGenerate}
					<span class="text-xs text-warning">Esto está tardando más de lo normal — la API puede estar lenta.</span>
				{:else if isStale && tip}
					<span class="text-xs text-warning">Los tips pueden estar desactualizados (hay datos nuevos o pasaron 3+ días)</span>
				{/if}
			</div>

			{#if error}
				<div class="bg-danger/10 border border-danger/30 rounded-lg p-4 mb-6">
					<p class="text-sm text-danger">{error}</p>
				</div>
			{/if}

			{#if tip}
				<div class="flex items-center justify-between mb-4">
					<h3 class="text-sm text-text-muted">Tus Tips Personalizados</h3>
					{#if tip.created_at}
						<span class="text-xs text-text-muted">Generado: {tip.created_at}</span>
					{/if}
				</div>
				<div class="space-y-3">
					{#each tipBlocks as t, i}
						<div class="bg-bg-secondary rounded-lg p-5 border border-border">
							<div class="flex items-baseline gap-3 mb-2">
								<span class="text-xs text-text-muted font-mono">{String(i + 1).padStart(2, '0')}</span>
								<h4 class="text-base font-semibold text-accent">{t.title}</h4>
							</div>
							{#if t.body}
								<p class="text-sm text-text-secondary leading-relaxed whitespace-pre-line">{t.body}</p>
							{/if}
						</div>
					{/each}
				</div>
			{:else}
				<div class="bg-bg-secondary rounded-lg p-6 border border-border text-center">
					<p class="text-text-muted mb-2">No se generaron tips aún.</p>
					<p class="text-xs text-text-muted">
						Empezá a registrar tu peso, meditación y estado de ánimo, y después generá tips personalizados.
					</p>
				</div>
			{/if}
		{/if}
	{/if}
</div>
