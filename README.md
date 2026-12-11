# ReDust - Redis rewritten in rust

This is my first public project, and also it is part of my path of learning rust. It is not ideal, but good copy of
redis with persistence storage and good test coverage.

To run with persistence:
`redust --aof {path}`

If aof is not present, all values will be stored in memory.

Command list:

- `SET {key} {value}` - sets value to key
- `GET {key}` - gets value with key, if persists
- `INCR {key}` - increments int value, if persists
- `DEL {key}` - deletes value
- `EXPIRE {key} {ttl(secs)}` - sets expire to key in ttl seconds
- `TTL {key}` - shows how much seconds left for key to expire
