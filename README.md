# FasoHub Pulse for Laravel Rust (`fasohub-pulse`)

> Observabilité temps réel, métriques applicatives et diagnostic pour Laravel Rust — port idiomatique de `laravel/pulse`.

[![Priorité](https://img.shields.io/badge/priorit%C3%A9-P2-blue)](https://github.com/FasoHub/ecosystem)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-green.svg)](LICENSE)

## À propos

`fasohub-pulse` fait partie de l’écosystème [FasoHub](https://github.com/FasoHub/ecosystem). Il porte les fonctionnalités de `laravel/pulse` vers **Laravel Rust**.

- Dépôt Go frère : [`FasoHub/pulse-go`](https://github.com/FasoHub/pulse-go)
- Roadmap globale : [`FasoHub/ecosystem`](https://github.com/FasoHub/ecosystem)
- Suivi de parité : [`docs/parity.md`](docs/parity.md)

## Installation

```bash
cargo add fasohub-pulse
```

## Compatibilité

| `fasohub-pulse` | Laravel Rust | Référence Laravel PHP |
|---|---|---|
| `0.1.x` (en préparation) | `0.4.x` | `11.x`, `12.x` (`laravel/pulse`) |

## Développement local

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Contribuer & Sécurité

Consulte [CONTRIBUTING.md](CONTRIBUTING.md) et [SECURITY.md](SECURITY.md).

## Licence

Distribué sous licence [MIT](LICENSE).
