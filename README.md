# MockingCrab

A fake REST API from one JSON file. One command, no Node, no Docker.

Your backend isn't ready yet? Write the data you expect in `mock.json`,
run `mockingcrab`, and point your frontend at `http://localhost:3000`.

## Install

```sh
cargo install mockingcrab
```

## Use

```sh
mockingcrab mock.json            # serve on port 3000
mockingcrab mock.json -p 8080    # another port
mockingcrab mock.json -d 800     # wait 800 ms before every answer (test loading spinners)
```

`mock.json`:

```json
{
  "users": [
    { "id": 1, "name": "Asha", "city": "Pune" },
    { "id": 2, "name": "Kabir", "city": "Delhi" }
  ],
  "profile": { "name": "Vanshika", "learning": "Rust" }
}
```

| Request | What you get |
|---|---|
| `GET /` | the list of resources |
| `GET /users` | the whole list |
| `GET /users/1` | one user, or 404 |
| `POST /users` | adds the JSON body, gives it the next id, 201 |
| `DELETE /users/1` | removes it, 204 |
| `GET /profile` | the object |

CORS is on, so a browser app on any port can call it.
Changes live in memory only: restart and you're back to the file.

## Why

- **Tiny:** one ~3 MB binary. No `node_modules`, no Docker image.
- **Fast to start:** ready the moment you press Enter.
- **Offline:** works on a plane.

Built while learning Rust in public.

## License

MIT