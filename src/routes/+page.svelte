<script lang="ts">
	import Trend from '$lib/Trend.svelte';
	import { dayTotals, weekTotals, withCheckups, num } from '$lib/plan';
	import { listPlan, listWeights, listMeditations, listFeelings, getLatestTip, getSettings } from '$lib/api';
	import { daysAgo, formatDate, today, localDateString } from '$lib/utils';
	import type { WeightEntry, MeditationSession, FeelingEntry, AiTip, AppSettings, PlanRecord } from '$lib/types';

	const weekAgo = daysAgo(7);
	const monthAgo = daysAgo(30);
	const todayStr = today();

	let allWeights = $state<WeightEntry[]>([]);
	let weights = $derived(allWeights.filter(w => w.date >= monthAgo));
	let records = $state<PlanRecord[]>([]);
	let days = $derived(records.filter(r => r.kind === 'day'));
	let controls = $derived(records.filter(r => r.kind === 'checkup'));
	let last = $derived(controls[0]);
	let day = $derived(days.find(d => d.date === todayStr));
	let daily = $derived(dayTotals(day));
	let weekly = $derived(weekTotals(days, todayStr));
	let meditations = $state<MeditationSession[]>([]);
	let feelings = $state<FeelingEntry[]>([]);
	let latestTip = $state<AiTip | null>(null);
	let settings = $state<AppSettings>({});
	let loading = $state(true);
	let loadError = $state<string | null>(null);

	let currentWeight = $derived(allWeights[0]?.weight_kg ?? null);
	let weightChange = $derived(
		weights.length >= 2 ? weights[0].weight_kg - weights[weights.length - 1].weight_kg : null
	);

	let weightGoalDiff = $derived.by(() => {
		if (!settings.weight_goal || !currentWeight) return null;
		return currentWeight - settings.weight_goal;
	});

	let startingWeight = $derived(controls[controls.length - 1]?.measurements.weight_kg);
	let goalReached = $derived.by(() => {
		const goal = settings.weight_goal;
		if (goal == null || weightGoalDiff == null) return false;
		if (startingWeight == null || startingWeight === goal) return Math.abs(weightGoalDiff) < 0.05;
		return startingWeight > goal ? weightGoalDiff <= 0 : weightGoalDiff >= 0;
	});

	let meditationsThisWeek = $derived(
		meditations.filter((m) => m.date >= weekAgo).length
	);
	let meditationMinutesThisWeek = $derived(
		meditations.filter((m) => m.date >= weekAgo).reduce((sum, m) => sum + m.duration_min, 0)
	);

	let meditationStreak = $derived.by(() => {
		if (meditations.length === 0) return 0;
		const dates = [...new Set(meditations.map((m) => m.date))].sort().reverse();
		let streak = 0;
		const todayDate = new Date();
		for (let i = 0; i < dates.length; i++) {
			const expected = new Date(todayDate);
			expected.setDate(expected.getDate() - i);
			if (dates[i] === localDateString(expected)) {
				streak++;
			} else {
				break;
			}
		}
		return streak;
	});

	let latestFeeling = $derived(feelings.length > 0 ? feelings[0] : null);

	let isFirstRun = $derived(
		allWeights.length === 0 && records.length === 0 &&
		meditations.length === 0 &&
		feelings.length === 0 &&
		!settings.api_key
	);

	// Streak notification: days since last activity
	let daysSinceLastEntry = $derived.by(() => {
		const allDates: string[] = [
			...allWeights.map(w => w.date),
			...records.map(r => r.date),
			...meditations.map(m => m.date),
			...feelings.map(f => f.date)
		];
		if (allDates.length === 0) return -1;
		const latest = allDates.sort().reverse()[0];
		const diff = Math.floor((new Date(todayStr).getTime() - new Date(latest).getTime()) / (1000 * 60 * 60 * 24));
		return diff;
	});

	$effect(() => {
		let cancelled = false;
		(async () => {
			try {
				const [w, m, f, t, s, plan] = await Promise.all([
					listWeights(undefined, todayStr),
					listMeditations(monthAgo),
					listFeelings(weekAgo),
					getLatestTip(),
					getSettings(),
					listPlan()
				]);
				if (cancelled) return;
				records = plan;
				allWeights = withCheckups(w, plan);
				meditations = m;
				feelings = f;
				latestTip = t;
				settings = s;
			} catch (e) {
				if (cancelled) return;
				loadError = e instanceof Error ? e.message : String(e);
				console.error('Failed to load home page data:', e);
			} finally {
				if (!cancelled) loading = false;
			}
		})();
		return () => { cancelled = true; };
	});
</script>

<div class="max-w-5xl">
	<h2 class="text-2xl font-bold mb-6">Inicio</h2>

	<!-- Quick Actions -->
	<div class="flex flex-wrap gap-3 mb-6">
		<a href="/weight" class="bg-accent hover:bg-accent-hover text-white px-4 py-2 rounded-lg text-sm font-medium transition-colors">+ Registrar Peso</a>
		<a href="/meditation" class="bg-accent hover:bg-accent-hover text-white px-4 py-2 rounded-lg text-sm font-medium transition-colors">+ Registrar Meditación</a>
		<a href="/feelings" class="bg-accent hover:bg-accent-hover text-white px-4 py-2 rounded-lg text-sm font-medium transition-colors">+ Registrar Ánimo</a>
		<a href="/tips" class="bg-bg-tertiary hover:bg-bg-hover text-text-secondary px-4 py-2 rounded-lg text-sm font-medium transition-colors border border-border">Ver Tips IA</a>
	</div>

	{#if loading}
		<p class="text-text-muted text-sm">Cargando...</p>
	{:else if loadError}
		<p class="text-sm text-danger">Error al cargar: {loadError}</p>
	{:else}
	<div class="tracker rounded-lg border border-border bg-bg-secondary p-5 mb-5 grid gap-5 lg:grid-cols-[1.35fr_1fr]">
		<a class="block group" href="/plan">
			<div class="flex justify-between items-baseline gap-2 mb-2">
				<h3 class="text-lg font-semibold group-hover:text-accent">Plan de hoy</h3>
				<span class="text-accent">{day ? daily.done + ' de 7 hábitos' : 'Registrar día'}</span>
			</div>
			<div class="flex items-center gap-1 mb-3" aria-hidden="true">
				{#each Array(7) as _, i}
					<span class="flex-1 h-1.5 rounded {i < daily.done ? 'bg-accent' : 'bg-border'}"></span>
				{/each}
			</div>
			<p>{daily.count}/4 comidas · {num(daily.kcal)} kcal · {daily.walk}/60 min de caminata</p>
			<p class="mt-1 text-text-secondary">Sueño {day?.sleep != null ? num(day.sleep) : '—'}/8 h · Calistenia {weekly.sessions}/3 esta semana</p>
		</a>
		<a href="/checkups" class="block group border-t lg:border-t-0 lg:border-l border-border pt-4 lg:pt-0 lg:pl-5">
			<h3 class="text-lg font-semibold group-hover:text-accent mb-2">Último control</h3>
			{#if last}
				<p class="text-text-secondary mb-1">{formatDate(last.date)}</p>
				<div class="flex gap-x-3 flex-wrap">
					{#each [['waist_cm', 'cm de cintura'], ['fat_pct', '% de grasa'], ['muscle_kg', 'kg de músculo']] as [key, unit]}
						{#if last.measurements[key] != null}<span>{num(last.measurements[key]!)} {unit}</span>{/if}
					{/each}
				</div>
			{:else}
				<p class="text-accent">Revisar el primer control</p>
			{/if}
		</a>
	</div>
	{#if isFirstRun}
		<div class="bg-accent/5 border border-accent/30 rounded-lg p-5 mb-6">
			<h3 class="text-sm font-medium text-accent mb-3">Primeros pasos</h3>
			<ol class="space-y-2 text-sm text-text-secondary list-decimal list-inside">
				<li>Registrá tu primer <a href="/weight" class="text-accent hover:text-accent-hover">peso</a>, <a href="/meditation" class="text-accent hover:text-accent-hover">meditación</a> o <a href="/feelings" class="text-accent hover:text-accent-hover">ánimo</a>.</li>
				<li>Pegá tu clave de Claude en <a href="/settings" class="text-accent hover:text-accent-hover">Configuración</a>.</li>
				<li>Generá <a href="/tips" class="text-accent hover:text-accent-hover">tips personalizados</a> con IA en base a tu data.</li>
			</ol>
		</div>
	{/if}
	<!-- Streak Warning -->
	{#if daysSinceLastEntry >= 2}
		<div class="bg-warning/10 border border-warning/30 rounded-lg p-4 mb-6">
			<p class="text-sm text-warning">
				Hace {daysSinceLastEntry} días que no registrás nada. ¡Seguí con tu racha!
			</p>
		</div>
	{/if}

	<div class="grid grid-cols-1 md:grid-cols-3 gap-4 mb-8">
		<a href="/weight" class="bg-bg-secondary rounded-lg p-5 border border-border hover:border-accent/50 transition-colors">
			<div class="flex items-center justify-between mb-3">
				<span class="text-text-muted text-sm">Peso actual</span>
				<span class="text-lg">⚖</span>
			</div>
			{#if currentWeight}
				<p class="text-3xl font-bold">{num(currentWeight)} <span class="text-lg text-text-muted">kg</span></p>
				<p class="text-xs text-text-secondary mt-1">{formatDate(allWeights[0].date)}</p>
				{#if weightChange !== null}
					<p class="text-sm mt-1 {weightChange > 0 ? 'text-warning' : weightChange < 0 ? 'text-accent' : 'text-text-muted'}">
						{weightChange > 0 ? '+' : ''}{weightChange.toFixed(1)} kg (30d)
					</p>
				{/if}
				{#if weightGoalDiff !== null}
					<p class="text-xs mt-1 text-text-muted">
						{#if goalReached}
							¡Llegaste a tu meta!
						{:else}
							{num(Math.abs(weightGoalDiff))} kg para tu meta de {settings.weight_goal} kg
						{/if}
					</p>
				{/if}
			{:else}
				<p class="text-text-muted text-sm">Sin registros aún</p>
			{/if}
		</a>

		<a href="/meditation" class="bg-bg-secondary rounded-lg p-5 border border-border hover:border-accent/50 transition-colors">
			<div class="flex items-center justify-between mb-3">
				<span class="text-text-muted text-sm">Meditación (esta semana)</span>
				<span class="text-lg">◎</span>
			</div>
			<p class="text-3xl font-bold">{meditationsThisWeek} <span class="text-lg text-text-muted">sesiones</span></p>
			<p class="text-sm text-text-secondary mt-1">
				{meditationMinutesThisWeek} min total · racha de {meditationStreak} días
			</p>
		</a>

		<a href="/feelings" class="bg-bg-secondary rounded-lg p-5 border border-border hover:border-accent/50 transition-colors">
			<div class="flex items-center justify-between mb-3">
				<span class="text-text-muted text-sm">Último estado de ánimo</span>
				<span class="text-lg">♡</span>
			</div>
			{#if latestFeeling}
				<p class="text-sm text-text-primary line-clamp-2">{latestFeeling.content}</p>
				<p class="text-xs text-text-muted mt-2">
					{formatDate(latestFeeling.date)}
					{#if latestFeeling.mood_score}
						· Ánimo: {latestFeeling.mood_score}/10
					{/if}
				</p>
			{:else}
				<p class="text-text-muted text-sm">Sin registros aún</p>
			{/if}
		</a>
	</div>

	{#if weights.length}
		<div class="bg-bg-secondary rounded-lg p-5 border border-border mb-6">
			<h3 class="text-sm text-text-secondary">Tendencia de peso (últimos 30 días)</h3>
			<Trend points={weights.map(w => ({ date: w.date, value: w.weight_kg }))} label="Peso" unit="kg" goal={settings.weight_goal} />
		</div>
	{/if}

	{#if latestTip}
		<div class="bg-bg-secondary rounded-lg p-5 border border-border">
			<div class="flex items-center justify-between mb-3">
				<h3 class="text-sm text-text-muted">Últimos Tips IA</h3>
				<a href="/tips" class="text-xs text-accent hover:text-accent-hover">Ver todos</a>
			</div>
			<p class="text-sm text-text-secondary whitespace-pre-line line-clamp-4">{latestTip.response}</p>
		</div>
	{:else}
		<div class="bg-bg-secondary rounded-lg p-5 border border-border text-center">
			<p class="text-text-muted text-sm">No hay tips IA aún.</p>
			<a href="/tips" class="text-accent text-sm hover:text-accent-hover">Generá tus primeros tips</a>
		</div>
	{/if}
	{/if}
</div>
