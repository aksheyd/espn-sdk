# espn-sdk

Unofficial ESPN Fantasy Football SDK for Node and TypeScript. Reads only. Not affiliated with ESPN. The API can change without notice.

```typescript
import { Client } from "espn-sdk";

const client = Client.publicClient();
const body = JSON.parse(await client.nflScoreboardBody(20251130, 20251201));
console.log(body.events.length);
```

Every `*Body` method is async and returns the ESPN body as a JSON string. `client.models()` opts in to smaller typed objects instead. The package ships native binaries for Linux x64 and arm64 (glibc 2.17 or later), macOS x64 and arm64, and Windows x64. musl and Alpine are not supported.

Guide: [docs/typescript.md](https://github.com/aksheyd/espn-sdk/blob/main/docs/typescript.md). License: MIT.
