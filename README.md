# httptpp

A minimal HTTP server for debugging API calls. Echoes every incoming request — URL, headers, and body — to stdout.

## Usage

```
httptpp <port>
```

```
$ httptpp 8080
Listening on http://0.0.0.0:8080
```

Point your client at it:

```
$ curl -X POST http://localhost:8080/api/test \
    -H "Content-Type: application/json" \
    -d '{"hello":"world"}'
```

Output:

```
=== 127.0.0.1:54321 ===
POST /api/test HTTP/1.1
host: localhost:8080
content-type: application/json
content-length: 17

{"hello":"world"}
---
```

## Install

```
cargo install --path .
```

## Build

```
cargo build --release
```
