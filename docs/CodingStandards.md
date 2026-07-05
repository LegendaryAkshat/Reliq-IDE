# Coding Standards

## General Principles

- SOLID design principles
- Clean Architecture with inward dependency flow
- Feature-based organization
- Composition over inheritance
- Strict typing everywhere
- Readable naming without abbreviations

## Rust

- Edition 2024
- Use `Result` for all fallible operations
- Custom error enums with `thiserror`
- No `unwrap()` or `expect()` in production code
- Public APIs only — keep internals private
- Run `cargo fmt` before committing
- Address all Clippy warnings

## TypeScript

- Strict mode enabled, no implicit `any`
- Feature folders own their components
- Design tokens for all colors and spacing in IDE surfaces — no hardcoded values
- **Exception:** `features/splash/` uses intentional branded dark/gold styling outside the graphite token system (see [Frontend.md](Frontend.md))
- Zustand for client state, TanStack Query for server state
- Central logger from `@reliq/shared`

## CSS

- TailwindCSS with design token CSS variables
- No hardcoded color values in IDE components
- Splash/login screens are exempt from token migration (branded experience)
- Use `@reliq/theme` tokens for programmatic access

## Testing

- Unit tests alongside source code
- Vitest for frontend unit tests
- Playwright for end-to-end tests
- Rust `#[test]` functions in each crate

## Prohibited

- TODO comments in committed code
- Placeholder hacks that bypass architecture
- Circular dependencies between crates
- Business logic duplicated in Zustand stores when it belongs in Rust API handlers
