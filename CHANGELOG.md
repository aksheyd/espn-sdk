# Changelog

## 0.2.1

0.2.0 was tagged but never published, because its release build failed. 0.2.1 is the first release with these changes.

Python and Node code written for 0.1 keeps working. Rust code that matches on `Error` may need a small change.

Added:

- `client.models()` in Python and Node: small typed results instead of the ESPN body. The `*_body` reads are still the default. Rust's mapped models now implement `Serialize`.
- Error codes, the same in every language. Python has an exception class for each kind of failure, all under `EspnError`, which is a `RuntimeError`. Node errors carry `code`, `status`, `retryAfter`, and `field`. See [docs/errors.md](docs/errors.md).
- `with_proxy(url)` and `with_max_retries(n)` on the client.
- An activity limit and a transaction type filter in Python and Node.

Changed:

- Brief failures are retried up to twice by default. `with_max_retries(0)` turns that off.
- A decode error names the ESPN field that changed, never its value.
- Rust: `Error` is `#[non_exhaustive]`, so a `match` needs a `_` arm.
- Rust: `Error::RateLimited` now holds `retry_after`. Match it as `Error::RateLimited { .. }`.

Fixed:

- Node: `withCookies` no longer throws while a read is running. Each read uses the settings it started with.
