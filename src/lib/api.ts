import { baseWeek, type Menu } from './menu';
import { weekOf } from './plan';
import { invoke } from '@tauri-apps/api/core';
import type {
	PlanRecord,
	Checkup,
	WeightEntry,
	MeditationSession,
	FeelingEntry,
	AiTip,
	CreateWeightRequest,
	CreateMeditationRequest,
	CreateFeelingRequest,
	UpdateWeightRequest,
	UpdateMeditationRequest,
	UpdateFeelingRequest,
	ExportData,
	AppSettings
} from './types';

export function isTauri(): boolean {
	return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

// Follow the port chosen by the embedded server when 3333 is occupied.
const API_BASE = import.meta.env.DEV ? 'http://localhost:3333' : '';

function tauriInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
	return invoke<T>(command, args);
}

async function httpGet<T>(path: string): Promise<T> {
	const resp = await fetch(`${API_BASE}${path}`);
	if (!resp.ok) throw new Error(await resp.text());
	return resp.json();
}

function httpPost(path: '/api/settings', body: AppSettings): Promise<void>;
function httpPost<T>(path: string, body?: unknown): Promise<T>;
async function httpPost<T>(path: string, body?: unknown): Promise<T | void> {
	const resp = await fetch(`${API_BASE}${path}`, {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: body ? JSON.stringify(body) : undefined
	});
	if (!resp.ok) throw new Error(await resp.text());
	const text = await resp.text();
	return text ? JSON.parse(text) : undefined;
}

async function httpPut<T>(path: string, body: unknown): Promise<T> {
	const resp = await fetch(`${API_BASE}${path}`, {
		method: 'PUT',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify(body)
	});
	if (!resp.ok) throw new Error(await resp.text());
	return resp.json();
}

async function httpDelete(path: string): Promise<void> {
	const resp = await fetch(`${API_BASE}${path}`, { method: 'DELETE' });
	if (!resp.ok) throw new Error(await resp.text());
}

// Weight
export async function createWeight(req: CreateWeightRequest): Promise<WeightEntry> {
	if (isTauri()) return tauriInvoke('cmd_create_weight', { req });
	return httpPost('/api/weight', req);
}

export async function listWeights(from?: string, to?: string): Promise<WeightEntry[]> {
	if (isTauri()) return tauriInvoke('cmd_list_weights', { from: from ?? null, to: to ?? null });
	const params = new URLSearchParams();
	if (from) params.set('from', from);
	if (to) params.set('to', to);
	const qs = params.toString();
	return httpGet(`/api/weight${qs ? '?' + qs : ''}`);
}

export async function updateWeight(id: number, req: UpdateWeightRequest): Promise<WeightEntry> {
	if (isTauri()) return tauriInvoke('cmd_update_weight', { id, req });
	return httpPut(`/api/weight/${id}`, req);
}

export async function deleteWeight(id: number): Promise<void> {
	if (isTauri()) return tauriInvoke('cmd_delete_weight', { id });
	return httpDelete(`/api/weight/${id}`);
}

// Meditation
export async function createMeditation(req: CreateMeditationRequest): Promise<MeditationSession> {
	if (isTauri()) return tauriInvoke('cmd_create_meditation', { req });
	return httpPost('/api/meditation', req);
}

export async function listMeditations(from?: string, to?: string): Promise<MeditationSession[]> {
	if (isTauri()) return tauriInvoke('cmd_list_meditations', { from: from ?? null, to: to ?? null });
	const params = new URLSearchParams();
	if (from) params.set('from', from);
	if (to) params.set('to', to);
	const qs = params.toString();
	return httpGet(`/api/meditation${qs ? '?' + qs : ''}`);
}

export async function updateMeditation(id: number, req: UpdateMeditationRequest): Promise<MeditationSession> {
	if (isTauri()) return tauriInvoke('cmd_update_meditation', { id, req });
	return httpPut(`/api/meditation/${id}`, req);
}

export async function deleteMeditation(id: number): Promise<void> {
	if (isTauri()) return tauriInvoke('cmd_delete_meditation', { id });
	return httpDelete(`/api/meditation/${id}`);
}

// Feelings
export async function createFeeling(req: CreateFeelingRequest): Promise<FeelingEntry> {
	if (isTauri()) return tauriInvoke('cmd_create_feeling', { req });
	return httpPost('/api/feelings', req);
}

export async function listFeelings(from?: string, to?: string): Promise<FeelingEntry[]> {
	if (isTauri()) return tauriInvoke('cmd_list_feelings', { from: from ?? null, to: to ?? null });
	const params = new URLSearchParams();
	if (from) params.set('from', from);
	if (to) params.set('to', to);
	const qs = params.toString();
	return httpGet(`/api/feelings${qs ? '?' + qs : ''}`);
}

export async function updateFeeling(id: number, req: UpdateFeelingRequest): Promise<FeelingEntry> {
	if (isTauri()) return tauriInvoke('cmd_update_feeling', { id, req });
	return httpPut(`/api/feelings/${id}`, req);
}

export async function deleteFeeling(id: number): Promise<void> {
	if (isTauri()) return tauriInvoke('cmd_delete_feeling', { id });
	return httpDelete(`/api/feelings/${id}`);
}

// AI Tips
export async function getLatestTip(): Promise<AiTip | null> {
	if (isTauri()) return tauriInvoke('cmd_get_latest_tip');
	return httpGet('/api/tips/latest');
}

export async function generateTips(): Promise<AiTip> {
	if (isTauri()) return tauriInvoke('cmd_generate_tips');
	return httpPost('/api/tips/generate');
}

export async function checkTipsStale(): Promise<boolean> {
	if (isTauri()) return tauriInvoke('cmd_check_tips_stale');
	return httpGet('/api/tips/stale');
}

// Export
export async function exportData(): Promise<ExportData> {
	if (isTauri()) return tauriInvoke('cmd_export_data');
	return httpGet('/api/export');
}

// Settings
export async function getSettings(): Promise<AppSettings> {
	if (isTauri()) return tauriInvoke('cmd_get_settings');
	return httpGet('/api/settings');
}

export async function saveSettings(settings: AppSettings): Promise<void> {
	if (isTauri()) return tauriInvoke('cmd_save_settings', { settings });
	await httpPost('/api/settings', settings);
}

export async function hasApiKey(): Promise<boolean> {
	if (isTauri()) return tauriInvoke('cmd_has_api_key');
	const s = await getSettings();
	return !!s.api_key;
}

export async function listPlan(): Promise<PlanRecord[]> {
	if (isTauri()) return tauriInvoke('cmd_list_plan');
	return httpGet('/api/plan');
}

export async function savePlan<T extends PlanRecord>(record: T): Promise<T> {
	if (isTauri()) return tauriInvoke('cmd_save_plan', { record });
	return httpPost('/api/plan', record);
}

export async function deletePlan(kind: PlanRecord['kind'], date: string): Promise<void> {
	if (isTauri()) return tauriInvoke('cmd_delete_plan', { kind, date });
	return httpDelete(`/api/plan/${kind}/${date}`);
}

export interface CheckupDraft {
	control: Checkup;
	personal_goal?: number;
}

export async function checkupDraft(): Promise<CheckupDraft | null> {
	return isTauri() ? tauriInvoke('cmd_checkup_draft') : null;
}

export async function getMenu(date: string): Promise<Menu> {
	const monday = weekOf(date)[0];
	const saved = isTauri() ? await tauriInvoke<Menu | null>('cmd_get_menu', { monday })
		: await httpGet<Menu | null>('/api/menus/' + monday);
	if (!saved) return baseWeek(date);
	for (const dish of saved.days.flat()) dish.time = dish.time.slice(0, 5);
	return saved;
}

export async function saveMenu(menu: Menu): Promise<Menu> {
	const request = { ...menu, days: menu.days.map(day => day.map(d => ({ ...d, time: d.time.slice(0, 5) + ':00' }))) };
	const saved = isTauri() ? await tauriInvoke<Menu>('cmd_save_menu', { menu: request })
		: await httpPost<Menu>('/api/menus', request);
	return { ...menu, revision: saved.revision };
}
