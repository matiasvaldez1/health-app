import { PDFDocument, StandardFonts, rgb, type PDFFont, type PDFPage } from 'pdf-lib';
import { invoke } from '@tauri-apps/api/core';
import { exportData, getSettings, isTauri } from './api';
import { dayTotals, mainMetrics, num, withCheckups } from './plan';
import type { Checkup, PlanDay } from './types';
import { formatDate, today } from './utils';

const avg = (values: number[]) => values.length ? values.reduce((a, b) => a + b, 0) / values.length : null;
const fmt = (value: number | null | undefined, unit = '') => value == null ? '—' : num(Number(value.toFixed(1))) + (unit ? ' ' + unit : '');

/** Summary of everything logged since the last checkup, to bring to the next appointment. */
export async function buildReport() {
	const [data, settings] = await Promise.all([exportData(), getSettings()]);
	const controls = data.plan.filter((r): r is Checkup => r.kind === 'checkup').sort((a, b) => a.date.localeCompare(b.date));
	const last = controls[controls.length - 1];
	const from = last?.date ?? data.plan.at(-1)?.date ?? today();
	const days = data.plan.filter((r): r is PlanDay => r.kind === 'day' && r.date >= from).sort((a, b) => a.date.localeCompare(b.date));
	const weights = withCheckups(data.weights, data.plan).filter(w => w.date >= from).reverse();
	const stats = days.map(dayTotals);
	const complete = days.filter((_, i) => stats[i].count === 4);

	const pdf = await PDFDocument.create();
	const regular = await pdf.embedFont(StandardFonts.Helvetica);
	const bold = await pdf.embedFont(StandardFonts.HelveticaBold);
	let page: PDFPage = pdf.addPage([595, 842]);
	let y = 790;
	const left = 50;
	const write = (text: string, opts: { font?: PDFFont; size?: number; x?: number; color?: number } = {}) => {
		const size = opts.size ?? 10.5;
		if (y < 60) { page = pdf.addPage([595, 842]); y = 790; }
		const shade = opts.color ?? 0.1;
		page.drawText(text, { x: opts.x ?? left, y, size, font: opts.font ?? regular, color: rgb(shade, shade, shade) });
	};
	const line = (text: string, opts: Parameters<typeof write>[1] = {}) => { write(text, opts); y -= (opts.size ?? 10.5) + 6; };
	const heading = (text: string) => { y -= 8; line(text, { font: bold, size: 13 }); };
	const row = (cells: string[], widths: number[], font = regular) => {
		let x = left;
		cells.forEach((cell, i) => { write(cell, { x, font }); x += widths[i]; });
		y -= 16.5;
	};
	const wrap = (text: string, width: number, size = 10.5) => {
		const out: string[] = [];
		for (const paragraph of text.split('\n')) {
			let current = '';
			for (const word of paragraph.split(/\s+/)) {
				const next = current ? current + ' ' + word : word;
				if (regular.widthOfTextAtSize(next, size) > width && current) { out.push(current); current = word; }
				else current = next;
			}
			out.push(current);
		}
		return out;
	};

	line('Informe para la consulta nutricional', { font: bold, size: 18 });
	line(`Período: ${formatDate(from)} al ${formatDate(today())}` + (last ? ' (desde el último control)' : ''), { color: 0.35 });

	heading('Mediciones');
	if (controls.length) {
		const first = controls[0];
		const widths = [190, 105, 105, 100];
		const single = first === last;
		row(single ? ['Indicador', formatDate(first.date)] : ['Indicador', formatDate(first.date), formatDate(last.date), 'Diferencia'], widths, bold);
		for (const [key, label, unit] of mainMetrics) {
			const a = first.measurements[key], b = last.measurements[key];
			if (a == null && b == null) continue;
			const diff = a != null && b != null ? (b - a > 0 ? '+' : '') + fmt(b - a, unit) : '—';
			row(single ? [label, fmt(a, unit)] : [label, fmt(a, unit), fmt(b, unit), diff], widths);
		}
	} else line('Todavía no hay controles cargados.');

	heading('Peso registrado en el período');
	if (weights.length) {
		const latest = weights[weights.length - 1];
		line(`${weights.length} pesajes · primero ${fmt(weights[0].weight_kg, 'kg')} · último ${fmt(latest.weight_kg, 'kg')} (${formatDate(latest.date)})`);
		line(`Cambio: ${fmt(latest.weight_kg - weights[0].weight_kg, 'kg')}` + (settings.weight_goal ? ` · meta personal ${fmt(settings.weight_goal, 'kg')}` : ''));
	} else line('Sin pesajes en el período.');

	heading('Adherencia al plan');
	if (days.length) {
		const inRange = complete.filter(d => { const k = dayTotals(d).kcal; return k >= 2300 && k <= 2400; }).length;
		const hunger = days.flatMap(d => d.hunger ? [d.hunger] : []);
		const sleep = days.flatMap(d => d.sleep != null ? [d.sleep] : []);
		row(['Días registrados', String(days.length)], [260, 200]);
		row(['Días con las 4 comidas', `${complete.length} (${Math.round(complete.length / days.length * 100)}%)`], [260, 200]);
		row(['Días en 2.300–2.400 kcal', String(inRange)], [260, 200]);
		row(['Promedio de kcal (días completos)', fmt(avg(complete.map(dayTotals).map(s => s.kcal)), 'kcal')], [260, 200]);
		row(['Días por debajo de 2.000 kcal', String(complete.filter(d => dayTotals(d).kcal < 2000).length)], [260, 200]);
		row(['Caminata promedio por día', fmt(avg(stats.map(s => s.walk)), 'min')], [260, 200]);
		row(['Clases de calistenia (objetivo 3 por semana)', String(days.reduce((s, d) => s + (d.sessions ?? 0), 0))], [260, 200]);
		row(['Sueño promedio', fmt(avg(sleep), 'h')], [260, 200]);
		row(['Hambre promedio (1 a 5)', fmt(avg(hunger))], [260, 200]);
	} else line('Sin registros diarios en el período.');

	const notes = days.filter(d => d.notes?.trim());
	if (notes.length) {
		heading('Notas y rendimiento');
		for (const d of notes.slice(-15)) {
			const lines = wrap(d.notes!.trim(), 400);
			write(formatDate(d.date), { font: bold });
			lines.forEach((text, i) => { write(text, { x: left + 95 }); y -= i === lines.length - 1 ? 18 : 15; });
		}
	}

	heading('Dudas para la consulta');
	for (let i = 0; i < 6; i++) {
		if (y < 60) { page = pdf.addPage([595, 842]); y = 790; }
		page.drawLine({ start: { x: left, y: y - 4 }, end: { x: 545, y: y - 4 }, thickness: 0.5, color: rgb(0.75, 0.75, 0.75) });
		y -= 26;
	}
	return { bytes: await pdf.save(), name: `informe-consulta-${today()}.pdf` };
}

export async function saveReport(): Promise<string> {
	const { bytes, name } = await buildReport();
	if (isTauri()) return invoke<string>('cmd_save_report', { name, bytes: Array.from(bytes) });
	const url = URL.createObjectURL(new Blob([bytes as BlobPart], { type: 'application/pdf' }));
	const a = Object.assign(document.createElement('a'), { href: url, download: name });
	a.click();
	setTimeout(() => URL.revokeObjectURL(url), 1000);
	return name;
}
