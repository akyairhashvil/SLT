# Life Ledger — Project Roadmap

> *A terminal-based cognitive operating system for the examined life.*

**Version:** 0.1.0-alpha  
**Last Updated:** January 2026  
**Status:** Architecture & Planning

---

## Table of Contents

1. [Project Philosophy](#project-philosophy)
2. [Architecture Decisions](#architecture-decisions)
3. [Technology Stack](#technology-stack)
4. [Core Feature Set](#core-feature-set)
5. [Data Model](#data-model)
6. [Project Structure](#project-structure)
7. [Development Phases](#development-phases)
8. [Open Questions](#open-questions)

---

## Project Philosophy

### Core Tenets

**Data Sovereignty** — All data resides locally in a user-controlled SQLite database. No cloud dependencies, no telemetry, no vendor lock-in. Your life's data belongs to you.

**Temporal Awareness** — Time is the universal dimension. Every entry exists in time; patterns emerge across time. The system understands days, weeks, seasons, and the rhythms of human life.

**Cross-Domain Intelligence** — Siloed apps create siloed understanding. By housing health, finance, productivity, and personal data together, correlations become visible. Does sleep affect spending? Does exercise predict mood? The data can finally speak.

**Terminal-Native** — The terminal is not a limitation but a liberation. Keyboard-driven, distraction-free, scriptable, composable. For those who live in the command line, this is home.

**Frictionless Capture** — The best tracking system is the one you actually use. Every interaction should be fast, intuitive, and forgiving. Natural language parsing, smart defaults, and quick-entry modes reduce the barrier to consistent tracking.

### Design Principles

- **Explicit over implicit** — The type system encodes domain rules; invalid states are unrepresentable
- **Composition over inheritance** — Small, focused modules that combine cleanly
- **Progressive disclosure** — Simple by default, powerful when needed
- **Offline-first** — Network is never required; sync is optional enhancement
- **Reversible operations** — Undo/redo as first-class citizens

---

## Architecture Decisions

### ADR-001: Language Choice — Rust

**Status:** Accepted

**Context:** We have existing Go expertise (see SSPT project) and familiarity with the Bubble Tea ecosystem. However, this project represents an opportunity for paradigm expansion.

**Decision:** Rust will be the implementation language.

**Rationale:**
- Ownership semantics enforce precise thinking about data flow
- Algebraic data types (enums with variants) model our diverse domains elegantly
- `Option<T>` and `Result<T, E>` eliminate null pointer exceptions and error-handling ceremony
- Pattern matching with exhaustiveness checking prevents missed cases
- Zero-cost abstractions allow expressive code without runtime penalty
- No garbage collector means predictable performance and crisp TUI responsiveness
- The learning investment yields transferable systems programming wisdom

**Consequences:**
- Steeper learning curve; borrow checker friction expected initially
- Slower compilation than Go
- Richer type system enables domain modeling impossible in Go
- Long-term maintenance benefits from compiler-enforced correctness

---

### ADR-002: TUI Framework — Ratatui

**Status:** Accepted

**Context:** Multiple Rust TUI options exist: `ratatui`, `cursive`, `tui-realm`, raw `crossterm`.

**Decision:** Ratatui (with crossterm backend) will provide the terminal UI layer.

**Rationale:**
- Most active community and development momentum
- Immediate-mode rendering aligns with Rust's ownership model
- Excellent documentation and example ecosystem
- Built-in widgets for tables, charts, sparklines — essential for dashboards
- Clean separation between rendering and state management

**Consequences:**
- Must implement our own component/view architecture atop the primitive widgets
- No Elm-architecture built-in (unlike Bubble Tea); we design our own state management

---

### ADR-003: Database — SQLite with rusqlite

**Status:** Accepted

**Context:** Data persistence options include SQLite, sled, RocksDB, or flat files.

**Decision:** SQLite via `rusqlite` crate, with optional SQLCipher encryption.

**Rationale:**
- Battle-tested reliability; ACID guarantees
- FTS5 extension enables full-text search across all domains
- Complex queries (joins, aggregations, window functions) for correlation analysis
- Single-file database simplifies backup and portability
- Ecosystem of tools for inspection and debugging
- Consistent with SSPT architecture (knowledge transfer)

**Consequences:**
- Schema migrations must be carefully managed
- rusqlite requires understanding of SQLite's type affinity system

---

### ADR-004: Configuration — TOML with XDG Compliance

**Status:** Accepted

**Decision:** Configuration stored in TOML format following XDG Base Directory Specification.

**Paths:**
- Config: `$XDG_CONFIG_HOME/lifeledger/config.toml` (default: `~/.config/lifeledger/`)
- Data: `$XDG_DATA_HOME/lifeledger/` (default: `~/.local/share/lifeledger/`)
- Cache: `$XDG_CACHE_HOME/lifeledger/` (default: `~/.cache/lifeledger/`)

**Rationale:**
- TOML is human-readable and Rust-native (serde support excellent)
- XDG compliance respects user environment and enables clean uninstalls

---

### ADR-005: CLI Parsing — Clap

**Status:** Accepted

**Decision:** Use `clap` crate with derive macros for command-line argument parsing.

**Rationale:**
- Industry standard for Rust CLI applications
- Derive macros reduce boilerplate
- Automatic help generation and shell completions
- Subcommand architecture maps cleanly to our domain structure

---

### ADR-006: State Management — Custom Elm-Inspired Architecture

**Status:** Proposed

**Context:** Ratatui provides rendering but not state management. We must design our own.

**Decision:** Implement an Elm-inspired Model-Update-View architecture.

**Structure:**
```
State (immutable) + Message → Update → New State
New State → View → Terminal Frame
```

**Rationale:**
- Proven pattern from SSPT/Bubble Tea experience
- Unidirectional data flow simplifies debugging
- Messages as enums leverage Rust's pattern matching
- Testable: pure update functions, deterministic rendering

---

### ADR-007: Error Handling Strategy

**Status:** Proposed

**Decision:** Use `thiserror` for library errors, `anyhow` for application-level error propagation.

**Rationale:**
- `thiserror` generates clean error types for domain-specific failures
- `anyhow` provides ergonomic error chaining for CLI/TUI context
- Separation keeps library code reusable while application code remains concise

---

### ADR-008: Async Runtime

**Status:** Under Discussion

**Context:** Some operations (file I/O, potential future sync) benefit from async.

**Options:**
1. **Synchronous only** — Simpler, sufficient for local-only operations
2. **Tokio** — Full-featured async runtime, possibly overkill
3. **smol** — Lightweight alternative

**Current Leaning:** Start synchronous; introduce async only when concrete need arises (e.g., background backup, sync features).

---

## Technology Stack

### Core Dependencies

| Crate | Purpose | Version Strategy |
|-------|---------|------------------|
| `ratatui` | Terminal UI framework | Latest stable |
| `crossterm` | Cross-platform terminal handling | Latest stable |
| `rusqlite` | SQLite bindings | Latest stable, `bundled` feature |
| `clap` | CLI argument parsing | v4.x with derive |
| `serde` | Serialization framework | Latest stable |
| `serde_json` | JSON support | Latest stable |
| `toml` | Configuration parsing | Latest stable |
| `chrono` | Date/time handling | Latest stable |
| `directories` | XDG path resolution | Latest stable |
| `thiserror` | Error type derivation | Latest stable |
| `anyhow` | Error propagation | Latest stable |
| `uuid` | Unique identifiers | v4 feature |
| `regex` | Pattern matching for NLP | Latest stable |

### Development Dependencies

| Crate | Purpose |
|-------|---------|
| `pretty_assertions` | Readable test diffs |
| `tempfile` | Temporary files for testing |
| `criterion` | Benchmarking |
| `insta` | Snapshot testing |

### Optional/Future Dependencies

| Crate | Purpose | When Needed |
|-------|---------|-------------|
| `sqlcipher` | Database encryption | Phase 2+ |
| `tokio` | Async runtime | If sync features added |
| `reqwest` | HTTP client | If API integrations added |
| `notify` | File watching | If live reload needed |

---

## Core Feature Set

### Overview

The system comprises **108 features** organized across **12 domains**. Each feature is discrete, testable, and represents a meaningful capability milestone.

### Feature Status Legend

- ⬜ Not started
- 🟨 In progress
- ✅ Complete
- 🔒 Blocked

---

### I. Foundation Layer (Features 1–12)

*The skeleton upon which everything hangs.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 1 | SQLite Core | Initialize and manage SQLite database with migrations | ⬜ | |
| 2 | Configuration System | TOML-based config with XDG directory compliance | ⬜ | |
| 3 | CLI Argument Parsing | Subcommands, flags, and options via clap | ⬜ | |
| 4 | TUI Shell | Ratatui-based interface with basic navigation | ⬜ | |
| 5 | Keyboard Event Loop | Input handling with modal keybindings | ⬜ | |
| 6 | View Router | Navigate between domain views | ⬜ | |
| 7 | Universal Tagging | Tag any entity; tags traverse domains | ⬜ | |
| 8 | Full-Text Search | SQLite FTS5 integration for cross-domain search | ⬜ | |
| 9 | Undo/Redo Stack | Command pattern for reversible operations | ⬜ | |
| 10 | Data Export (JSON) | Export entire database to portable JSON | ⬜ | |
| 11 | Data Export (CSV) | Domain-specific CSV exports | ⬜ | |
| 12 | Data Import | Ingest JSON/CSV with conflict resolution | ⬜ | |

---

### II. Temporal Architecture (Features 13–20)

*Time as the universal dimension.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 13 | Day Boundaries | Configurable day-start time (for night owls) | ⬜ | |
| 14 | Week/Month/Year Views | Temporal aggregation across all domains | ⬜ | |
| 15 | Sprint Integration | Optional 90/30 cycle awareness (SSPT-inspired) | ⬜ | |
| 16 | Recurring Entries | Templates with recurrence rules | ⬜ | |
| 17 | Streaks Engine | Track consecutive-day completion | ⬜ | |
| 18 | Historical Comparison | "This week vs. last week" for any metric | ⬜ | |
| 19 | Date Range Queries | Filter any view by arbitrary date ranges | ⬜ | |
| 20 | Timezone Awareness | Proper handling for travelers | ⬜ | |

---

### III. Corporeal Domain — Health & Body (Features 21–32)

*Stewardship of the physical vessel.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 21 | Calorie Logging | Quick-entry with food search/favorites | ⬜ | |
| 22 | Macronutrient Tracking | Protein, carbs, fat with daily targets | ⬜ | |
| 23 | Micronutrient Awareness | Optional vitamin/mineral tracking | ⬜ | |
| 24 | Water Intake | Hydration logging with daily goals | ⬜ | |
| 25 | Sleep Logging | Bedtime, wake time, quality rating | ⬜ | |
| 26 | Exercise Sessions | Modality, duration, intensity, notes | ⬜ | |
| 27 | Body Measurements | Weight, dimensions, custom metrics | ⬜ | |
| 28 | Medication Tracking | Dosage, timing, adherence monitoring | ⬜ | |
| 29 | Supplement Log | Separate from medication for clarity | ⬜ | |
| 30 | Symptom Journal | Track chronic condition patterns | ⬜ | |
| 31 | Menstrual Cycle | Optional cycle tracking with predictions | ⬜ | |
| 32 | Biometric Import | Ingest data from fitness device exports | ⬜ | |

---

### IV. Financial Domain (Features 33–44)

*Cartography of capital flows.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 33 | Expense Entry | Amount, category, vendor, notes | ⬜ | |
| 34 | Income Entry | Multiple streams, irregular income support | ⬜ | |
| 35 | Category Hierarchy | Nested categories (Food → Groceries → Produce) | ⬜ | |
| 36 | Budget Envelopes | Set monthly limits per category | ⬜ | |
| 37 | Budget Alerts | Warnings at 80%, 100% thresholds | ⬜ | |
| 38 | Subscription Tracker | Recurring expenses with renewal alerts | ⬜ | |
| 39 | Net Worth Snapshots | Periodic asset/liability logging | ⬜ | |
| 40 | Debt Payoff Tracker | Balances, interest rates, projections | ⬜ | |
| 41 | Savings Goals | Target amounts with progress visualization | ⬜ | |
| 42 | Tax Flag | Mark expenses as tax-relevant | ⬜ | |
| 43 | Multi-Currency | Support for travelers and remote workers | ⬜ | |
| 44 | Financial Reports | Monthly/yearly summaries with trends | ⬜ | |

---

### V. The Prompt Grimoire (Features 45–52)

*A library of incantations for conversing with machines.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 45 | Prompt Storage | Save prompts with title, body, tags | ⬜ | |
| 46 | Model Annotations | Tag prompts with target models | ⬜ | |
| 47 | Prompt Versioning | Track iterations and evolution | ⬜ | |
| 48 | Effectiveness Rating | Score prompts after use | ⬜ | |
| 49 | Template Variables | `{{placeholder}}` syntax for reuse | ⬜ | |
| 50 | Prompt Categories | Coding, writing, analysis, roleplay, etc. | ⬜ | |
| 51 | Clipboard Integration | Copy prompt to clipboard instantly | ⬜ | |
| 52 | Prompt Usage Log | When used, with which model, outcomes | ⬜ | |

---

### VI. Productivity & Tasks (Features 53–60)

*The architecture of getting things done.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 53 | Task Capture | Quick inbox for unprocessed items | ⬜ | |
| 54 | Task Properties | Priority, effort, due date, context | ⬜ | |
| 55 | Subtask Nesting | Hierarchical task breakdown | ⬜ | |
| 56 | Project Containers | Group related tasks | ⬜ | |
| 57 | Context Filtering | @home, @work, @errands, @computer | ⬜ | |
| 58 | Daily Review | Guided end-of-day reflection workflow | ⬜ | |
| 59 | Weekly Review | Aggregated progress and planning | ⬜ | |
| 60 | Pomodoro Timer | Built-in focus timer with session logging | ⬜ | |

---

### VII. Knowledge & Learning (Features 61–68)

*Cultivation of the epistemic self.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 61 | Reading Log | Books, papers, articles with status | ⬜ | |
| 62 | Reading Notes | Attach notes to reading entries | ⬜ | |
| 63 | Learning Goals | Skills to acquire with milestones | ⬜ | |
| 64 | Course Tracker | Track progress through courses/tutorials | ⬜ | |
| 65 | TIL Journal | "Today I Learned" quick capture | ⬜ | |
| 66 | Skill Inventory | Self-assessed proficiency levels | ⬜ | |
| 67 | Quote Collection | Save meaningful quotes with attribution | ⬜ | |
| 68 | Idea Capture | Fleeting thoughts deserving a home | ⬜ | |

---

### VIII. Social & Relational (Features 69–76)

*The topology of human connection.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 69 | Contact Registry | People you want to stay connected with | ⬜ | |
| 70 | Last Contact Date | Track when you last reached out | ⬜ | |
| 71 | Contact Reminders | "Haven't talked to X in 30 days" | ⬜ | |
| 72 | Important Dates | Birthdays, anniversaries per contact | ⬜ | |
| 73 | Gift Ideas | Per-person gift brainstorm storage | ⬜ | |
| 74 | Gratitude Log | Daily gratitude entries | ⬜ | |
| 75 | Favor Ledger | Favors given and received (optional) | ⬜ | |
| 76 | Social Energy Budget | For introverts managing interaction load | ⬜ | |

---

### IX. Inner Life & Creativity (Features 77–84)

*The examined interior.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 77 | Mood Tracking | Simple scale with optional notes | ⬜ | |
| 78 | Journal Entries | Free-form daily writing | ⬜ | |
| 79 | Dream Log | Capture dreams upon waking | ⬜ | |
| 80 | Personal Wins | Archive achievements and victories | ⬜ | |
| 81 | Media Log | Films, series, games, albums with ratings | ⬜ | |
| 82 | Writing Word Count | Track creative writing progress | ⬜ | |
| 83 | Project Progress | Track creative project milestones | ⬜ | |
| 84 | Wishlist | Things you want to buy/experience/do | ⬜ | |

---

### X. Life Administration (Features 85–92)

*The mundane machinery of existence.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 85 | Document Expiry | Passport, licenses, insurance renewals | ⬜ | |
| 86 | Warranty Tracker | Product warranties with expiration alerts | ⬜ | |
| 87 | Maintenance Schedules | Home, vehicle, equipment upkeep | ⬜ | |
| 88 | Pantry Inventory | Track household consumables | ⬜ | |
| 89 | Plant Care Log | Watering, fertilizing schedules | ⬜ | |
| 90 | Pet Care Log | Vet visits, medications, feeding | ⬜ | |
| 91 | Travel History | Where you've been, when, notes | ⬜ | |
| 92 | Errand Templates | Recurring errand checklists | ⬜ | |

---

### XI. Intelligence Layer (Features 93–100)

*Where correlation becomes insight.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 93 | Cross-Domain Correlation | Detect patterns across domains | ⬜ | |
| 94 | Anomaly Detection | Flag unusual spending, sleep, etc. | ⬜ | |
| 95 | Trend Visualization | ASCII sparklines and charts | ⬜ | |
| 96 | Goal Progress Dashboard | Unified view of all tracked goals | ⬜ | |
| 97 | Daily Digest | Morning summary of relevant data | ⬜ | |
| 98 | Natural Language Entry | Parse "spent $45 on dinner with Sam" | ⬜ | |
| 99 | Smart Suggestions | "You usually log coffee at 9am" | ⬜ | |
| 100 | Weekly Insights Report | Auto-generated reflection prompts | ⬜ | |

---

### XII. System & Polish (Features 101–108)

*The refinements that make it joyful.*

| # | Feature | Description | Status | Notes |
|---|---------|-------------|--------|-------|
| 101 | Theme System | Customizable color schemes | ⬜ | |
| 102 | Vim-Style Navigation | hjkl, modal editing | ⬜ | |
| 103 | Command Palette | Fuzzy-searchable command launcher | ⬜ | |
| 104 | Help System | Context-sensitive keybinding display | ⬜ | |
| 105 | Database Encryption | SQLCipher for sensitive data | ⬜ | |
| 106 | Backup Automation | Scheduled local backups | ⬜ | |
| 107 | Shell Integration | Pipeable output, scriptable queries | ⬜ | |
| 108 | Plugin Architecture | Extensibility for custom domains | ⬜ | |

---

## Data Model

### Core Entities (Preliminary)

```rust
// Universal identifier for all entities
type EntityId = Uuid;

// Every entity can be tagged
struct Tag {
    id: EntityId,
    name: String,
    color: Option<String>,
}

// Universal timestamp handling
struct Timestamp {
    utc: DateTime<Utc>,
    local_offset: FixedOffset,
}

// Base trait for all trackable entities
trait Trackable {
    fn id(&self) -> EntityId;
    fn created_at(&self) -> Timestamp;
    fn updated_at(&self) -> Timestamp;
    fn tags(&self) -> &[Tag];
}
```

### Domain Entities (Sketch)

```rust
// Health Domain
enum HealthEntry {
    Meal {
        id: EntityId,
        timestamp: Timestamp,
        description: String,
        calories: Option<u32>,
        protein_g: Option<f32>,
        carbs_g: Option<f32>,
        fat_g: Option<f32>,
        tags: Vec<Tag>,
    },
    Sleep {
        id: EntityId,
        sleep_time: Timestamp,
        wake_time: Timestamp,
        quality: Option<u8>,  // 1-5
        notes: Option<String>,
        tags: Vec<Tag>,
    },
    Exercise {
        id: EntityId,
        timestamp: Timestamp,
        modality: String,
        duration_minutes: u32,
        intensity: Option<u8>,  // 1-10
        notes: Option<String>,
        tags: Vec<Tag>,
    },
    Water {
        id: EntityId,
        timestamp: Timestamp,
        amount_ml: u32,
    },
    // ... other variants
}

// Financial Domain
struct Money {
    amount: Decimal,
    currency: Currency,
}

enum FinanceEntry {
    Expense {
        id: EntityId,
        timestamp: Timestamp,
        amount: Money,
        category_id: EntityId,
        vendor: Option<String>,
        notes: Option<String>,
        is_tax_relevant: bool,
        tags: Vec<Tag>,
    },
    Income {
        id: EntityId,
        timestamp: Timestamp,
        amount: Money,
        source: String,
        category_id: Option<EntityId>,
        notes: Option<String>,
        tags: Vec<Tag>,
    },
    // ... other variants
}

// Prompt Grimoire
struct Prompt {
    id: EntityId,
    title: String,
    body: String,
    version: u32,
    parent_id: Option<EntityId>,  // For versioning chain
    models: Vec<String>,          // Target models
    effectiveness: Option<u8>,    // 1-5
    category: Option<String>,
    tags: Vec<Tag>,
    created_at: Timestamp,
    updated_at: Timestamp,
}
```

### Database Schema (Preliminary)

```sql
-- Core tables
CREATE TABLE tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    color TEXT
);

CREATE TABLE entity_tags (
    entity_id TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    tag_id TEXT NOT NULL REFERENCES tags(id),
    PRIMARY KEY (entity_id, tag_id)
);

-- Health domain
CREATE TABLE health_meals (
    id TEXT PRIMARY KEY,
    timestamp_utc TEXT NOT NULL,
    local_offset INTEGER NOT NULL,
    description TEXT NOT NULL,
    calories INTEGER,
    protein_g REAL,
    carbs_g REAL,
    fat_g REAL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE health_sleep (
    id TEXT PRIMARY KEY,
    sleep_time_utc TEXT NOT NULL,
    wake_time_utc TEXT NOT NULL,
    local_offset INTEGER NOT NULL,
    quality INTEGER CHECK (quality BETWEEN 1 AND 5),
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Financial domain
CREATE TABLE finance_categories (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    parent_id TEXT REFERENCES finance_categories(id),
    budget_monthly REAL,
    budget_currency TEXT
);

CREATE TABLE finance_expenses (
    id TEXT PRIMARY KEY,
    timestamp_utc TEXT NOT NULL,
    local_offset INTEGER NOT NULL,
    amount REAL NOT NULL,
    currency TEXT NOT NULL DEFAULT 'USD',
    category_id TEXT REFERENCES finance_categories(id),
    vendor TEXT,
    notes TEXT,
    is_tax_relevant INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Prompt grimoire
CREATE TABLE prompts (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    parent_id TEXT REFERENCES prompts(id),
    effectiveness INTEGER CHECK (effectiveness BETWEEN 1 AND 5),
    category TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE prompt_models (
    prompt_id TEXT NOT NULL REFERENCES prompts(id),
    model_name TEXT NOT NULL,
    PRIMARY KEY (prompt_id, model_name)
);

-- Full-text search
CREATE VIRTUAL TABLE fts_entries USING fts5(
    entity_id,
    entity_type,
    content,
    tokenize='porter'
);
```

---

## Project Structure

```
lifeledger/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── ROADMAP.md                 # This document
├── LICENSE
│
├── src/
│   ├── main.rs                # Entry point, CLI setup
│   ├── lib.rs                 # Library root
│   │
│   ├── cli/
│   │   ├── mod.rs
│   │   ├── commands.rs        # Subcommand definitions
│   │   └── args.rs            # Argument parsing
│   │
│   ├── config/
│   │   ├── mod.rs
│   │   ├── settings.rs        # Configuration struct
│   │   └── paths.rs           # XDG path resolution
│   │
│   ├── db/
│   │   ├── mod.rs
│   │   ├── connection.rs      # SQLite connection management
│   │   ├── migrations.rs      # Schema migrations
│   │   └── queries/           # Domain-specific queries
│   │       ├── mod.rs
│   │       ├── health.rs
│   │       ├── finance.rs
│   │       └── prompts.rs
│   │
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── common.rs          # Shared types (EntityId, Timestamp, Tag)
│   │   ├── health.rs          # Health domain entities
│   │   ├── finance.rs         # Finance domain entities
│   │   ├── prompts.rs         # Prompt grimoire entities
│   │   ├── tasks.rs           # Productivity entities
│   │   ├── knowledge.rs       # Learning domain entities
│   │   ├── social.rs          # Social domain entities
│   │   ├── inner.rs           # Journal, mood, creativity
│   │   └── admin.rs           # Life administration entities
│   │
│   ├── tui/
│   │   ├── mod.rs
│   │   ├── app.rs             # Main application state
│   │   ├── event.rs           # Event handling
│   │   ├── input.rs           # Keyboard input processing
│   │   ├── router.rs          # View navigation
│   │   ├── theme.rs           # Color schemes
│   │   │
│   │   ├── views/
│   │   │   ├── mod.rs
│   │   │   ├── dashboard.rs   # Main dashboard
│   │   │   ├── health.rs      # Health domain views
│   │   │   ├── finance.rs     # Finance domain views
│   │   │   ├── prompts.rs     # Prompt grimoire views
│   │   │   └── ...
│   │   │
│   │   └── widgets/
│   │       ├── mod.rs
│   │       ├── sparkline.rs   # Custom sparkline widget
│   │       ├── calendar.rs    # Calendar widget
│   │       ├── entry_form.rs  # Generic entry form
│   │       └── ...
│   │
│   ├── services/
│   │   ├── mod.rs
│   │   ├── search.rs          # Full-text search service
│   │   ├── export.rs          # JSON/CSV export
│   │   ├── import.rs          # Data import with conflict resolution
│   │   ├── backup.rs          # Backup automation
│   │   └── nlp.rs             # Natural language parsing
│   │
│   └── error.rs               # Error types
│
├── migrations/
│   ├── 001_initial_schema.sql
│   ├── 002_add_fts.sql
│   └── ...
│
├── tests/
│   ├── integration/
│   └── fixtures/
│
└── docs/
    ├── architecture.md
    ├── keybindings.md
    └── user_guide.md
```

---

## Development Phases

### Phase 0: Environment Setup (Week 1)
- [ ] Initialize Cargo project with workspace structure
- [ ] Configure CI/CD (GitHub Actions)
- [ ] Set up linting (clippy) and formatting (rustfmt)
- [ ] Establish testing patterns
- [ ] Create development environment documentation

### Phase 1: Foundation (Weeks 2–4)
**Goal:** Bootable TUI with database, config, and basic navigation.

**Features:** 1–6 (SQLite, Config, CLI, TUI Shell, Keyboard, Router)

**Milestones:**
- [ ] `lifeledger` launches and displays a frame
- [ ] Configuration loads from XDG paths
- [ ] SQLite database initializes with migrations
- [ ] hjkl navigation between placeholder views
- [ ] `:q` or `Ctrl+C` exits cleanly

### Phase 2: First Domain — Finance (Weeks 5–7)
**Goal:** Fully functional expense/income tracking.

**Features:** 33–36 (Expense Entry, Income Entry, Categories, Budgets)

**Milestones:**
- [ ] Add expense via form
- [ ] Add income via form
- [ ] Category CRUD with hierarchy
- [ ] Monthly budget display with progress bars
- [ ] Basic financial summary view

### Phase 3: Second Domain — Health (Weeks 8–10)
**Goal:** Core health tracking operational.

**Features:** 21, 24, 25, 26 (Calories, Water, Sleep, Exercise)

**Milestones:**
- [ ] Quick calorie entry
- [ ] Water intake with daily goal
- [ ] Sleep logging with quality
- [ ] Exercise session logging
- [ ] Daily health summary view

### Phase 4: Prompt Grimoire (Weeks 11–12)
**Goal:** Prompt management for AI power users.

**Features:** 45–48, 51 (Storage, Models, Versioning, Rating, Clipboard)

**Milestones:**
- [ ] Create and edit prompts
- [ ] Tag prompts with target models
- [ ] Version history navigation
- [ ] Copy to clipboard with one key
- [ ] Prompt browser with search

### Phase 5: Cross-Cutting Features (Weeks 13–15)
**Goal:** Features that span all domains.

**Features:** 7–12, 19, 95 (Tags, Search, Undo/Redo, Export/Import, Date Ranges, Sparklines)

**Milestones:**
- [ ] Universal tagging with tag browser
- [ ] Full-text search across all domains
- [ ] Undo/redo for all mutations
- [ ] JSON and CSV export
- [ ] Date range filtering in all views
- [ ] Sparkline visualizations

### Phase 6: Intelligence Layer (Weeks 16–18)
**Goal:** The correlation engine that makes it magical.

**Features:** 93–97 (Correlation, Anomalies, Trends, Dashboard, Digest)

**Milestones:**
- [ ] Cross-domain query engine
- [ ] Anomaly detection alerts
- [ ] Trend visualization in dashboard
- [ ] Daily digest generation
- [ ] Goal progress unified view

### Phase 7: Polish & Remaining Domains (Weeks 19–24)
**Goal:** Complete the vision.

**Features:** Remaining features from all domains

**Milestones:**
- [ ] All 12 domains operational
- [ ] Theme system with multiple schemes
- [ ] Command palette
- [ ] Context-sensitive help
- [ ] Plugin architecture foundation

### Phase 8: Hardening (Weeks 25–26)
**Goal:** Production readiness.

**Focus Areas:**
- [ ] Performance optimization
- [ ] Error handling audit
- [ ] Documentation completion
- [ ] Release packaging (binaries, Homebrew, AUR)

---

## Open Questions

### Technical

1. **Async or sync?** — Start sync, introduce async only when needed?
2. **Plugin system design** — Dynamic loading (FFI/WASM) or static compilation?
3. **Natural language parsing** — Custom regex-based parser or external NLP crate?
4. **Multi-device sync** — Future scope? If so, what protocol? (CRDTs? Git-based?)

### Product

1. **Mobile companion?** — Out of scope or future consideration?
2. **Data portability standards** — Adopt existing formats where applicable?
3. **Accessibility** — Screen reader compatibility requirements?

### Process

1. **Release cadence** — Rolling releases or versioned milestones?
2. **Community involvement** — Open source from day one or after v1.0?

---

## Appendix A: Keybinding Philosophy

Following Vim conventions where sensible:

| Key | Action |
|-----|--------|
| `h/j/k/l` | Navigate left/down/up/right |
| `g` | Go to (prefix for navigation) |
| `d` | Delete (with confirmation) |
| `e` | Edit |
| `n` | New entry |
| `/` | Search |
| `?` | Help |
| `Enter` | Confirm/Select |
| `Esc` | Cancel/Back |
| `Tab` | Next field |
| `Shift+Tab` | Previous field |
| `Ctrl+S` | Save |
| `Ctrl+Z` | Undo |
| `Ctrl+Y` | Redo |
| `:` | Command mode |

---

## Appendix B: Color Palette (Default Theme)

```
Background:     #1a1b26
Foreground:     #c0caf5
Selection:      #33467c
Comment:        #565f89
Red:            #f7768e
Green:          #9ece6a
Yellow:         #e0af68
Blue:           #7aa2f7
Magenta:        #bb9af7
Cyan:           #7dcfff
```

*Inspired by Tokyo Night theme for terminal harmony.*

---

## Changelog

### 2026-01-17
- Initial roadmap creation
- Defined 108 features across 12 domains
- Established architecture decisions (ADR-001 through ADR-008)
- Outlined preliminary data model and project structure
- Created 8-phase development timeline

---

*This document is a living artifact. It will evolve as we learn.*
