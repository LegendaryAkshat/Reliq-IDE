# Contributing

## Commit Convention

This project follows [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>

[optional body]
```

### Types

| Type | Description |
|------|-------------|
| `feat` | New feature |
| `fix` | Bug fix |
| `docs` | Documentation only |
| `style` | Formatting, no code change |
| `refactor` | Code change, no feature or fix |
| `test` | Adding or updating tests |
| `chore` | Maintenance tasks |
| `ci` | CI/CD changes |

### Examples

```
feat(terminal): add session listing command
fix(config): validate log level on startup
docs(readme): update prerequisites
```

## Development Workflow

1. Create a feature branch from `develop`
2. Read [docs/README.md](README.md) for IDE structure; follow [Coding Standards](CodingStandards.md)
3. Run linting and tests — see [Testing.md](Testing.md)
4. Submit a pull request with a clear description

## Pre-Submission Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace -- -D warnings` passes
- [ ] `cargo test --workspace` passes
- [ ] `npm run typecheck` passes
- [ ] `npm run lint` passes
- [ ] `npm run test` passes

## Pull Request Guidelines

- Keep PRs focused and reviewable
- Include a test plan in the PR description
- Reference related issues when applicable
- Ensure CI passes before requesting review
