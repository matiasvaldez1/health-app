# Health Tracker

App local de seguimiento de salud para macOS, con acceso desde el navegador.

## Funcionalidades

- **Plan diario** — cuatro comidas con kcal editables, extras, caminatas, horas de sueño, calistenia y notas de rendimiento. La semana va de lunes a domingo.
- **Controles** — mediciones antropométricas por fecha, comparación con la primera consulta y gráfico por indicador.
- **Registro de peso** — pesajes diarios y pesos de los controles en un mismo gráfico
- **Registro de meditación** — sesiones con fecha, hora, duración y calendario mensual
- **Diario de estado de ánimo** — entradas de texto libre con puntaje de ánimo (1-10)
- **Tips de salud con IA** — tips personalizados generados por Claude basados en tus datos
- **Dashboard** — resumen con métricas, tendencias, racha y acciones rápidas
- **Meta de peso** — configurá un objetivo y seguí tu progreso
- **Timer de meditación** — cronómetro integrado que autocompleta la duración
- **Exportar datos** — descargá tus datos en JSON o CSV

## Seguimiento del plan

En **Plan diario**, marcá cada comida para cargar las kcal orientativas del menú base o escribí el valor de tu alternativa. Los extras se suman al total. El rango de referencia es 2.300 a 2.400 kcal, con un mínimo de 2.000. El contador suma cuatro comidas, dos bloques de 30 minutos de caminata y ocho horas de sueño. Una caminata continua de una hora cuenta como dos bloques. Las tres clases de calistenia se siguen por semana. Usá **Guardar día** antes de cambiar de fecha.

En **Controles**, cargá únicamente las mediciones que tengas. Cada fecha admite un control, que podés editar o eliminar. La suma de pliegues se calcula si están los ocho. Los pesajes de consulta se editan desde el control. La meta personal se configura por separado.

Los registros de plan y controles se guardan en SQLite y se incluyen en JSON y CSV. La generación de tips de IA no recibe estos registros. Si existe un archivo local `checkup-draft.json` en la carpeta de datos, la app de escritorio ofrece revisar el control y elegir si cambia la meta antes de guardar. El borrador queda fuera de la exportación y se oculta mientras exista un control para esa fecha.

## Stack

- **Desktop**: [Tauri v2](https://v2.tauri.app/) (Rust)
- **Frontend**: [Svelte 5](https://svelte.dev/) + [Tailwind CSS v4](https://tailwindcss.com/)
- **Base de datos**: SQLite (local, WAL mode)
- **Servidor HTTP**: [Axum](https://github.com/tokio-rs/axum) (embebido, sirve frontend + API REST en `:3333`)
- **IA**: API de Claude (Anthropic) para tips de salud

## Requisitos

- Node.js 20+ (usar `nvm use 20`)
- Rust (instalar via [rustup](https://rustup.rs/))
- pnpm (`npm install -g pnpm`)
- Xcode Command Line Tools (`xcode-select --install`)

## Setup

```bash
git clone git@github-personal:matiasvaldez1/health-app.git
cd health-app
nvm use 20
pnpm install
```

## Desarrollo

```bash
pnpm tauri dev
```

Esto abre la app nativa + el servidor HTTP en `http://localhost:3333`.

## Build

```bash
pnpm tauri build
```

Genera:
- `src-tauri/target/release/bundle/macos/Health Tracker.app`
- `src-tauri/target/release/bundle/dmg/Health Tracker_0.1.0_aarch64.dmg`

Para instalar: copiar el `.app` a `/Applications/`.

## Arquitectura

```
Tauri v2 (ventana nativa macOS)
├── Svelte 5 Frontend (SPA)
│   └── Comunicación via Tauri IPC (desktop) o HTTP fetch (browser)
│
└── Rust Backend
    ├── Tauri IPC commands
    ├── Axum HTTP server (:3333) ← acceso desde el navegador
    ├── SQLite (compartido, modo WAL)
    └── Cliente API de Claude (reqwest)
```

Desktop y navegador comparten la misma base de datos — no necesita sincronización.

## Datos

Los datos se guardan localmente en:

```
~/Library/Application Support/com.matiasvaldez.health-tracker/health-tracker.db
```

La clave de API se guarda en:

```
~/Library/Application Support/com.matiasvaldez.health-tracker/config.json
```

## Estructura del proyecto

```
health-tracker/
├── src/                      # Frontend (Svelte 5)
│   ├── lib/
│   │   ├── api.ts            # Capa API unificada (Tauri IPC vs HTTP)
│   │   ├── types.ts          # Interfaces TypeScript
│   │   └── utils.ts          # Helpers de fecha/hora
│   └── routes/
│       ├── +page.svelte      # Dashboard
│       ├── plan/              # Registro diario y resumen semanal
│       ├── checkups/          # Controles antropométricos
│       ├── weight/            # Registro de peso
│       ├── meditation/        # Registro de meditación
│       ├── feelings/          # Diario de estado de ánimo
│       ├── tips/              # Tips de salud con IA
│       └── settings/          # Configuración
├── src-tauri/                # Backend (Rust)
│   ├── src/
│   │   ├── lib.rs            # Entry point
│   │   ├── db.rs             # Pool SQLite + migraciones
│   │   ├── models.rs         # Structs y DTOs
│   │   ├── plan.rs           # Validación y persistencia de hábitos y controles
│   │   ├── services.rs       # Lógica de negocio (CRUD)
│   │   ├── commands.rs       # Comandos Tauri IPC
│   │   ├── handlers.rs       # Handlers REST (Axum)
│   │   ├── server.rs         # Router y servidor HTTP
│   │   └── claude.rs         # Integración API de Claude
│   └── migrations/
│       ├── 001_init.sql      # Esquema inicial
│       └── 002_plan.sql      # Registros por fecha y tipo
└── README.md
```
