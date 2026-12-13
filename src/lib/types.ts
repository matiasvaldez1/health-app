export interface WeightEntry {
	id?: number;
	weight_kg: number;
	date: string;
	notes?: string;
	created_at?: string;
	updated_at?: string;
}

export interface MeditationSession {
	id?: number;
	date: string;
	time: string;
	duration_min: number;
	notes?: string;
	created_at?: string;
	updated_at?: string;
}

export interface FeelingEntry {
	id?: number;
	date: string;
	content: string;
	mood_score?: number;
	created_at?: string;
	updated_at?: string;
}

export interface AiTip {
	id?: number;
	data_hash: string;
	response: string;
	entries_count: number;
	created_at?: string;
}

export interface CreateWeightRequest {
	weight_kg: number;
	date: string;
	notes?: string;
}

export interface CreateMeditationRequest {
	date: string;
	time: string;
	duration_min: number;
	notes?: string;
}

export interface CreateFeelingRequest {
	date: string;
	content: string;
	mood_score?: number;
}

export interface UpdateWeightRequest {
	weight_kg?: number;
	date?: string;
	notes?: string;
}

export interface UpdateMeditationRequest {
	date?: string;
	time?: string;
	duration_min?: number;
	notes?: string;
}

export interface UpdateFeelingRequest {
	date?: string;
	content?: string;
	mood_score?: number;
}

export interface ExportData {
	menus: import('./menu').Menu[];
	plan: PlanRecord[];
	weights: WeightEntry[];
	meditations: MeditationSession[];
	feelings: FeelingEntry[];
}

export interface AppSettings {
	api_key?: string;
	weight_goal?: number;
	reminders?: boolean;
}

export interface PlanDay {
	kind: 'day';
	date: string;
	breakfast?: number | null;
	lunch?: number | null;
	snack?: number | null;
	dinner?: number | null;
	extras?: number | null;
	hunger?: number | null;
	walk_am?: number | null;
	walk_pm?: number | null;
	sleep?: number | null;
	sessions?: number | null;
	notes?: string | null;
}

export interface Checkup {
	kind: 'checkup';
	date: string;
	measurements: Record<string, number | undefined>;
	notes?: string | null;
}

export type PlanRecord = PlanDay | Checkup;
