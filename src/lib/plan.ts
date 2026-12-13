import type { PlanDay, PlanRecord, WeightEntry } from './types';
import { localDateString } from './utils';

export const meals = [
	['breakfast', 'Desayuno', 550],
	['lunch', 'Almuerzo', 750],
	['snack', 'Merienda', 550],
	['dinner', 'Cena', 540]
] as const;

export function dayTotals(day?: PlanDay) {
	const count = meals.filter(([key]) => day?.[key]).length;
	const kcal = meals.reduce((sum, [key]) => sum + (day?.[key] ?? 0), day?.extras ?? 0);
	const walk = (day?.walk_am ?? 0) + (day?.walk_pm ?? 0);
	// Both half-hour blocks can be completed in one walk.
	const done = count + Math.min(2, Math.floor(walk / 30)) + Number((day?.sleep ?? 0) >= 8);
	return { count, kcal, walk, done };
}

export function shiftDate(date: string, offset: number) {
	const d = new Date(date + 'T12:00:00');
	d.setDate(d.getDate() + offset);
	return localDateString(d);
}

export function weekOf(date: string) {
	const monday = shiftDate(date, -((new Date(date + 'T12:00:00').getDay() + 6) % 7));
	return Array.from({ length: 7 }, (_, i) => shiftDate(monday, i));
}

export function weekTotals(days: PlanDay[], date: string) {
	const week = weekOf(date);
	const rows = days.filter(d => week.includes(d.date));
	return {
		sessions: rows.reduce((sum, d) => sum + (d.sessions ?? 0), 0),
		walk: rows.reduce((sum, d) => sum + dayTotals(d).walk, 0),
		targetDays: rows.filter(d => {
			const { kcal, count } = dayTotals(d);
			return count === 4 && kcal >= 2300 && kcal <= 2400;
		}).length
	};
}

export function num(value: number) {
	return value.toLocaleString('es-AR', { maximumFractionDigits: 2 });
}

export const mainMetrics = [
	['weight_kg', 'Peso', 'kg'],
	['waist_cm', 'Cintura', 'cm'],
	['fat_pct', 'Grasa corporal', '%'],
	['fat_kg', 'Masa grasa', 'kg'],
	['muscle_kg', 'Tejido muscular', 'kg'],
	['folds_mm', 'Suma de 8 pliegues', 'mm'],
	['adipose_muscle', 'Índice adiposo/muscular', '']
] as const;

export const folds = [
	['abdominal_mm', 'Abdominal', 'mm'],
	['iliac_mm', 'Cresta ilíaca', 'mm'],
	['supraspinal_mm', 'Supraespinal', 'mm'],
	['subscapular_mm', 'Subescapular', 'mm'],
	['thigh_mm', 'Muslo', 'mm'],
	['leg_mm', 'Pierna', 'mm'],
	['triceps_mm', 'Tríceps', 'mm'],
	['biceps_mm', 'Bíceps', 'mm']
] as const;

export const groups = [
	['Indicadores principales', mainMetrics],
	['Composición y perímetros', [
		['lean_kg', 'Masa libre de grasa', 'kg'],
		['adipose_kg', 'Tejido adiposo', 'kg'],
		['bone_kg', 'Tejido óseo', 'kg'],
		['residual_kg', 'Tejido residual', 'kg'],
		['height_cm', 'Altura', 'cm'],
		['arm_cm', 'Brazo relajado', 'cm'],
		['thigh_cm', 'Muslo medio', 'cm']
	]],
	['Pliegues individuales', folds],
	['Distribución del tejido adiposo', [
		['upper_pct', 'Superior', '%'], ['central_pct', 'Central', '%'], ['lower_pct', 'Inferior', '%']
	]],
	['Índices del informe', [
		['bmi', 'IMC', 'kg/m²'], ['waist_height', 'Cintura/talla', ''],
		['waist_hip', 'Cintura/cadera', ''], ['conicity', 'Conicidad', ''],
		['muscle_bone', 'Índice músculo/óseo', ''], ['mesomorphy', 'Mesomorfia', '']
	]]
] as const;

export type Metric = readonly [string, string, string];
export const metrics: Metric[] = groups.flatMap<Metric>(([, items]) => items);

export function foldSum(values: Record<string, number | undefined>) {
	if (folds.every(([key]) => values[key] != null)) {
		return Number(folds.reduce((sum, [key]) => sum + values[key]!, 0).toFixed(2));
	}
}

export type WeighIn = WeightEntry & { checkup?: boolean };

export function withCheckups(weights: WeightEntry[], records: PlanRecord[]): WeighIn[] {
	const controls = records.flatMap(r => r.kind === 'checkup' && r.measurements.weight_kg
		? [{ weight_kg: r.measurements.weight_kg, date: r.date, checkup: true }] : []);
	return [...controls, ...weights].sort((a, b) => b.date.localeCompare(a.date));
}
