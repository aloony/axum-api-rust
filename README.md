# axum-api

A small Q&A REST API: questions and their answers. Rust, [axum](https://docs.rs/axum), [sqlx](https://docs.rs/sqlx) (compile-time checked queries), Postgres 16.

## Run it

```sh
cp env.example .env              # set POSTGRES_PASSWORD
docker compose up --watch        # db + api (restarts on file change), listens on :8000
```

Without Docker for the API: start only the db (`docker compose up db`) and run `cargo run`. `DATABASE_URL` comes from `.env`.

The schema is `migrations/0001_init.sql`. Postgres applies it on first start of an **empty** volume. After changing it, run `docker compose down -v` to recreate the db.

## Tests

```sh
cargo test                                # needs the db container running
docker compose run --rm api cargo test    # same, inside the api container
```

Tests send requests to the real router (`app()` in `src/main.rs`) with `tower::ServiceExt::oneshot`, so no port is opened. They run against a real Postgres. Each `#[sqlx::test]` gets its own throwaway database with `migrations/` applied, so tests are isolated and can run in parallel. There are no mocks, because the behavior worth testing (FK violations, cascade deletes) lives in the database.

## Endpoints

| Method | Path | Notes |
|---|---|---|
| GET | `/health` | liveness |
| POST / GET | `/questions` | body: `{title, description}` |
| GET / DELETE | `/questions/{id}` | |
| POST / GET | `/answers` | body: `{question_id, content}` |
| GET / DELETE | `/answers/{id}` | |

## Layout

```
src/main.rs         router (app()) + startup
src/handlers.rs     one function per endpoint
src/models.rs       DB row types (Serialize + FromRow)
src/serializers.rs  request body types
src/utils.rs        sqlx error → HTTP status
src/tests.rs        API tests
migrations/         SQL schema
```
