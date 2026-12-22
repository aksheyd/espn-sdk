# espn-sdk

Unofficial ESPN Fantasy Football SDK for Python. Reads only. Not affiliated with ESPN. The API can change without notice.

```python
import asyncio, json
import espn_sdk

async def main():
    client = espn_sdk.Client.public()
    body = json.loads(await client.nfl_scoreboard_body(20251130, 20251201))
    print(len(body["events"]))

asyncio.run(main())
```

Every `*_body` method is async and returns the ESPN body as a JSON string. `client.models()` opts in to smaller dicts instead. Guide: [docs/python.md](https://github.com/aksheyd/espn-sdk/blob/main/docs/python.md). License: MIT.
