# SOLID Kata (Java · TypeScript · PHP · Rust)

A hands-on refactoring kata to practice the five SOLID principles. The same five exercises are available in **four languages**, so the language is never a barrier: pick the one you are most comfortable with. Each version contains intentionally naïve implementations and a suite of tests that act as acceptance criteria for your refactors.

## What you will practice
- S — Single Responsibility Principle
- O — Open/Closed Principle
- L — Liskov Substitution Principle
- I — Interface Segregation Principle
- D — Dependency Inversion Principle

On a fresh clone most tests **fail on purpose**: only the "should keep the same behavior" tests pass. Your job is to refactor the production code until every test of a principle is green.

## Pick your language

| Language | Folder | Prerequisites | Run all tests | Run one principle |
|---|---|---|---|---|
| Java | [`java/`](java) | JDK 21+, Maven | `mvn -q test` | `mvn -q -Dtest=SrpRefactoTest test` |
| TypeScript | [`typescript/`](typescript) | Node.js 22+ | `npm install` then `npm test` | `npx vitest run tests/srp.test.ts` |
| PHP | [`php/`](php) | PHP 8.2+, Composer | `composer install` then `vendor/bin/phpunit` | `vendor/bin/phpunit --testsuite srp` |
| Rust | [`rust/`](rust) | Rust stable (cargo) | `cargo test --no-fail-fast` | `cargo test --test srp` |

All commands are run from inside the language folder.

### Repository structure
```
java/        src/main/java/<principle>/   tests in src/test/java/<principle>/
typescript/  src/<principle>/             tests in tests/<principle>.test.ts
php/         src/<Principle>/             tests in tests/<Principle>/
rust/        src/<principle>/             tests in tests/<principle>.rs
```

### Naming per language
The exercises are identical; only the naming conventions of each language change.

| Concept | Java / TypeScript / PHP | Rust |
|---|---|---|
| Invoice methods | `summary()`, `saveToFile(path)`, `sendEmail(to)` | `summary()`, `save_to_file(path)`, `send_email(to)` |
| Discount | `DiscountCalculator.computeDiscount(type, amount)` | `DiscountCalculator::compute_discount(type, amount)` |
| Fat contract | `interface MultiFunctionDevice` | `trait MultiFunctionDevice` |
| Base bird | `class Bird` with `fly()` | `trait Bird` with `fly()` |
| Notification | `NotificationService.notifyUser(channel, message)` | `NotificationService::notify_user(channel, message)` |
| "Not supported" hack | `throw` (`UnsupportedOperationException` / `Error` / `BadMethodCallException`) | `panic!` |
| Abstraction | `interface` (or abstract class for OCP) | `trait` |

### Language-specific notes
- **Java / PHP** — the structural tests use reflection to inspect the classes of each package / namespace (`Kata\Srp`, `Kata\Ocp`, …). In PHP, keep one class or interface per file (PSR-4 autoloading).
- **TypeScript** — types are erased at runtime, so the structural tests parse your sources with the TypeScript compiler API. Declare contracts with `interface` (an object `type` alias also works) and give methods explicit parameter and return types.
- **Rust** — there is no runtime reflection, so the structural tests parse your sources with [`syn`](https://docs.rs/syn). When you add a file in a principle folder, declare and re-export it in that folder's `mod.rs` (`mod my_file;` + `pub use my_file::*;`). Contracts are `trait`s; strings may be `&str` or `String`.

## Getting started
1. Clone this repository and `cd` into the folder of your language.
2. Run all tests (see the table above).
3. Pick one principle at a time and refactor the production code until its test(s) pass.
4. Commit in small steps.

## The exercises
Below is a short brief of the smells you will find and typical refactoring directions. Do not take this as the only solution; if the tests pass and the design aligns with the principle, you’re good.

### 1) SRP — Single Responsibility (`srp`)
Current code: `Invoice` knows how to format, persist, and send itself.

Goal: Split responsibilities so each class has one reason to change.
- Keep `Invoice` focused on invoice data and domain behavior (e.g., `summary()`).
- Extract persistence into a separate collaborator (e.g., `InvoiceRepository` or `InvoiceFileStorage`) with a method taking `(invoice, path)`.
- Extract communication into another collaborator (e.g., `EmailService`) with a method taking `(invoice, to)`.
- Inject or pass collaborators instead of hard-coding side effects.

### 2) OCP — Open/Closed (`ocp`)
Current code: `DiscountCalculator` switches on a `customerType` string.

Goal: Make it easy to add new discount types without modifying existing code.
- Introduce a `DiscountPolicy` abstraction with an `apply(amount)` method and one implementation per customer type.
- `DiscountCalculator` must no longer receive the customer type as a string.
- Keep default behavior for unknown types clearly defined.

### 3) LSP — Liskov Substitution (`lsp`)
Current code: `Bird` exposes `fly()`, which is not valid for all birds, making `Ostrich` throw / panic.

Goal: Subtypes must be substitutable for their base without breaking expectations.
- Separate capabilities (extract a `Flyable` contract with `fly()`) so non-flying birds don’t inherit invalid behavior.
- Ensure clients relying on the base type don’t get runtime errors for a valid subtype.

### 4) ISP — Interface Segregation (`isp`)
Current code: `MultiFunctionDevice` forces `OldPrinter` and `PhotoCopier` to implement unsupported operations.

Goal: Prefer many client-specific interfaces over one fat interface.
- Split `MultiFunctionDevice` into narrow contracts like `Printer`, `Scanner`, `Fax` (and remove the fat one).
- Have concrete devices implement only what they support.

### 5) DIP — Dependency Inversion (`dip`)
Current code: `NotificationService` depends directly on concrete senders and string channels.

Goal: Depend on abstractions, not concretions.
- Introduce a `MessageSender` abstraction with `send(message): string`.
- Make `EmailSender` and `SmsSender` implement it.
- Inject a `MessageSender` through the `NotificationService` constructor and expose a `notify(message)` method; no `new` and no string switch in the high-level policy.

## Working style suggestions
- Change one principle at a time. Keep commits small and focused.
- Preserve behavior; use tests as a safety net.
- Prefer constructor injection for required dependencies.
- Keep public APIs stable unless tests indicate a required change.

## Continuous integration
Each language has its own GitHub Actions workflow (`.github/workflows/<language>.yml`). It runs on pushes to branches other than `main`, only when files of that language changed.

## FAQ
- Q: Can I introduce new classes, interfaces or traits?
  A: Yes—especially to express roles/abstractions for each principle.
- Q: Can I change method signatures?
  A: If the tests rely on them, prefer adding overloads/adapters instead of breaking changes.

## License
This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.

Copyright (c) 2025 java-solid-kata contributors

---
Have fun, refactor safely, and focus on clarity over cleverness!
