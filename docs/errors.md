# Errors

Every failure has a stable `code`, the same in Rust (`Error::code()`), Python (`e.code`), and Node (`e.code`). An error never contains a cookie, a proxy URL, or a value from the ESPN body.

| Code | Python class | Meaning |
|---|---|---|
| `LEAGUE_NOT_VISIBLE` | `LeagueNotVisibleError` | ESPN refused the cookies that were sent. They expired, or that account is not in the league. |
| `UNAUTHORIZED` | `AuthError` | ESPN wants cookies and none were sent. The league is private. |
| `FORBIDDEN` | `ForbiddenError` | ESPN returned 403. |
| `NOT_FOUND` | `NotFoundError` | ESPN returned 404. No such league or season. |
| `PLAYER_NOT_FOUND` | `NotFoundError` | A player card was asked for a player id ESPN does not have. |
| `RATE_LIMITED` | `RateLimitError` | ESPN returned 429. The error carries the wait in seconds when ESPN sent one. |
| `HTTP_STATUS` | `EspnError` | ESPN returned another failing status. |
| `REDIRECT` | `EspnError` | ESPN redirected. The SDK does not follow redirects. |
| `TIMEOUT` | `NetworkError` | No answer within the time limit. |
| `CONNECT` | `NetworkError` | The connection, or the proxy, failed. |
| `REQUEST` | `NetworkError` | The request or response broke partway. |
| `DECODE` | `DecodeError` | ESPN changed the type of a known field. The error names the field. |
| `INVALID_COOKIES` | `InputError` | A cookie value has a character a cookie cannot hold. |
| `INVALID_PROXY` | `InputError` | The proxy is not an `http` or `https` URL. |
| `INVALID_DATE_WINDOW` | `InputError` | The dates are not a valid YYYYMMDD range, or `nfl_scoreboard` was given more than 366 days. |
| `INVALID_WEEK_RANGE` | `InputError` | The week range is backwards or longer than a season. |
| `INVALID_TRANSACTION_TYPE` | `InputError` | A transaction type name is not one the SDK knows. |
| `INVALID_PLAYER_FILTER` | `InputError` | A player filter names a position, NFL team, or sort the SDK does not know, or has a limit of 0. |
| `INVALID_SCORING` | `InputError` | The scoring name is not `standard` or `ppr`. |
| `MISSING_LEAGUE_ID` | `InputError` | A read that needs a league ran on a public client. |
| `PAGE_CAP` | `EspnError` | A joined player read stopped at the page limit instead of returning a partial list. |

`LeagueNotVisibleError` is an `AuthError`. Every Python class is an `EspnError`, which is a `RuntimeError`.

## Retries

One request is retried up to 2 times after a brief failure: `CONNECT`, `REQUEST`, and HTTP 502, 503, and 504. The waits are 250 ms, then 1 second, unless ESPN sends `Retry-After`.

HTTP 429 is retried only when ESPN sends `Retry-After`. If ESPN asks for more than 10 seconds, the error is returned at once so the caller can decide. Timeouts are not retried.

Set the limit with `with_max_retries(n)` in Rust and Python, or `withMaxRetries(n)` in Node. `0` turns retries off.

## Proxies

The SDK connects directly and ignores `HTTPS_PROXY` and similar variables. To use a proxy, pass its URL:

- Rust: `Client::public()?.with_proxy("http://user:pass@host:8080")?`
- Python: `client.with_proxy("http://user:pass@host:8080")`
- Node: `client.withProxy("http://user:pass@host:8080")`

ESPN traffic stays encrypted inside the proxy tunnel, so the proxy does not see the cookies.
