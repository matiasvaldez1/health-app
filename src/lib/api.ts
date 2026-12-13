import { baseWeek, type Menu } from './menu';
import { weekOf } from './plan';
import { invoke } from '@tauri-apps/api/core';
import type {
	PlanRecord,
	Checkup,
	WeightEntry,
	CreateWeightRequest,
	UpdateWeightRequest,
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

// Feelings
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
