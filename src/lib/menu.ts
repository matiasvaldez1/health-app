import { num, weekOf } from './plan';

export type Unit = 'g' | 'ml' | 'u' | 'porción';
export interface Ingredient { name: string; amount?: number | null; unit: Unit }
export interface Dish { name: string; kcal?: number | null; time: string; ingredients: Ingredient[] }
export interface Menu {
	monday: string;
	revision: number;
	days: Dish[][];
	stock: Record<string, number>;
	bought: Record<string, number>;
}
export const weekdays = ['Lunes', 'Martes', 'Miércoles', 'Jueves', 'Viernes', 'Sábado', 'Domingo'];
export const times = ['08:30', '13:00', '17:00', '21:00'];
const fruit: Ingredient = { name: 'Fruta mediana', amount: 1, unit: 'u' };
const eggs: Ingredient = { name: 'Huevos', amount: 4, unit: 'u' };
const sides: Ingredient[] = [
	{ name: 'Verduras', amount: null, unit: 'porción' },
	{ name: 'Aceite de oliva', amount: 5, unit: 'ml' }
];
const recipes: Omit<Dish, 'time'>[] = [
	{ name: 'Huevos con pan y fruta', kcal: 550, ingredients: [eggs, { name: 'Pan', amount: 90, unit: 'g' }, fruit] },
	{ name: 'Huevos con Rapiditas y fruta', kcal: 550, ingredients: [eggs, { name: 'Rapiditas', amount: 3, unit: 'u' }, fruit] },
	{ name: 'Pollo con arroz', kcal: 750, ingredients: [
		{ name: 'Pechuga de pollo', amount: 250, unit: 'g' }, { name: 'Arroz en crudo', amount: 120, unit: 'g' }, ...sides
	] },
	{ name: 'Yogur con granola y fruta', kcal: 500, ingredients: [
		{ name: 'Yogur griego', amount: 300, unit: 'g' }, { name: 'Granola', amount: 60, unit: 'g' }, fruit
	] },
	{ name: 'Merluza con papa', kcal: 540, ingredients: [
		{ name: 'Merluza', amount: 150, unit: 'g' }, { name: 'Papa', amount: 250, unit: 'g' }, ...sides
	] }
];

export function options(index: number): Dish[] {
	const dishes = index === 0 ? [recipes[0], recipes[1]] : index === 2 ? [recipes[3]]
		: [recipes[index === 1 ? 2 : 4], ...['Milanesa', 'Tacos', 'Tarta'].map(name => ({ name, ingredients: [], kcal: null }))];
	return [...dishes, { name: 'Otra comida', ingredients: [], kcal: null }].map(d => ({
		...d, time: times[index], ingredients: d.ingredients.map(i => ({ ...i }))
	}));
}

export function baseWeek(date: string, alternate = true): Menu {
	const dates = weekOf(date);
	return {
		monday: dates[0], revision: 0, stock: {}, bought: {},
		days: dates.map((_, i) => times.map((_, j) => options(j)[alternate && j === 0 ? i % 2 : 0]))
	};
}

export function ingredients(dish: Dish, servings = 1) {
	return dish.ingredients.map(i => i.amount == null ? i.name + ' (a definir)' :
		num(i.amount * servings) + ' ' + i.unit + ' de ' + i.name.toLowerCase()).join(' · ');
}
export function describe(d: Dish) {
	return [d.name, ingredients(d)].filter(Boolean).join(' · ');
}

export function plannedKcal(day: Dish[]) {
	return day.every(d => d.kcal) ? day.reduce((sum, dish) => sum + dish.kcal!, 0) : null;
}

export function shopping(menu: Menu) {
	const items = new Map<string, { key: string; name: string; amount: number; unit: Unit; missing: number }>();
	for (const d of menu.days.flat()) {
		for (const i of d.ingredients) {
			const key = i.name.trim().toLowerCase() + '|' + i.unit;
			const item = items.get(key) ?? { key, name: i.name, unit: i.unit, amount: 0, missing: 0 };
			if (i.amount == null) item.missing++;
			else item.amount = Number((item.amount + i.amount).toFixed(3));
			items.set(key, item);
		}
	}
	return [...items.values()].sort((a,b) => a.name.localeCompare(b.name, 'es')).map(i => {
		const needed = Math.max(0, Number((i.amount - (menu.stock[i.key] || 0)).toFixed(3)));
		const bought = menu.bought[i.key] ?? 0;
		return { ...i, needed, left: Math.max(0, Number((needed - bought).toFixed(3))) };
	});
}

// Approximate weight change from raw to cooked, to portion batch cooking. Confirm with the nutritionist.
export const cookedFactor: Record<string, number> = {
	'arroz en crudo': 2.7,
	'pechuga de pollo': 0.75,
	merluza: 0.8,
	papa: 0.95
};

export function sameDish(a: Dish, b: Dish) {
	return a.name === b.name && JSON.stringify(a.ingredients) === JSON.stringify(b.ingredients);
}

/** Distinct dishes of the week with how many times each one is planned, for batch cooking. */
export function prepList(menu: Menu) {
	const list: { dish: Dish; count: number }[] = [];
	for (const dish of menu.days.flat()) {
		const found = list.find(item => sameDish(item.dish, dish));
		if (found) found.count++;
		else list.push({ dish, count: 1 });
	}
	return list.sort((a, b) => b.count - a.count);
}

export function menuForDay(menu: Menu, date: string) {
	return menu.days[weekOf(date).indexOf(date)];
}
