# Blog Project

Cargo workspace из четырёх крейтов: веб-сервер блога, клиентская библиотека, CLI-клиент и WASM-фронтенд.

## Архитектура

```
blog-project/
├── blog-server   — HTTP (Actix-Web, :8080) + gRPC (Tonic, :50051) бэкенд
├── blog-client   — библиотека с единым API (HTTP/gRPC транспорт)
├── blog-cli      — CLI-клиент на базе blog-client (clap)
└── blog-wasm     — WASM-фронтенд для браузера (wasm-bindgen + gloo-net)
```

### инструкция для быстрого старта
в проекте присутствует файл для дебаггера VSCode .vscode/tasks.json.
для быстрого старта проекта можно использовать команды:
- docker-up - запустить docker compose
- docker-down - остановить docker compose
- docker-reset - остановить и удалить контейнеры и перезапустить docker compose
- cargo-build-workspace - собрать весь workspace
- cargo-check-workspace - проверить весь workspace
- wasm-pack-build - собрать WASM-фронтенд

`Так же после запуска основного сервера можно будет перейти на http://localhost:8080/ и посмотреть на доступные endpoints, протестировать их через curl или браузер.`


### blog-server

Clean architecture:
- **domain/** — модели `User`, `Post`, доменные ошибки.
- **application/** — `AuthService` (регистрация/логин), `BlogService` (CRUD постов).
- **data/** — репозитории PostgreSQL через `sqlx`.
- **infrastructure/** — подключение к БД, JWT (jsonwebtoken), логирование (tracing).
- **presentation/** — HTTP handlers, JWT middleware, gRPC-сервис.

### blog-client

- `BlogClient` с методами: `register`, `login`, `create_post`, `get_post`, `update_post`, `delete_post`, `list_posts`.
- Выбор транспорта: `Transport::Http(url)` или `Transport::Grpc(addr)`.
- Единый тип ошибок `BlogClientError`.

### blog-cli

- Команды: `register`, `login`, `create`, `get`, `update`, `delete`, `list`.
- Флаги: `--grpc` для gRPC-транспорта, `--server` для адреса.
- JWT-токен сохраняется в `.blog_token`.

### blog-wasm

- WASM-модуль с формами регистрации/логина, CRUD постов.
- JWT хранится в `localStorage`.
- Сборка через `wasm-pack`.

## Установка и зависимости

### Требования

- Rust (stable, 1.75+)
- PostgreSQL (12+)
- protoc (Protocol Buffers compiler)
- wasm-pack (для WASM-фронтенда)

### Установка protoc

```bash
# macOS
brew install protobuf

# Ubuntu/Debian
sudo apt install -y protobuf-compiler

# Проверка
protoc --version
```

### Установка wasm-pack

```bash
cargo install wasm-pack
```

### Настройка окружения

1. Поднимите PostgreSQL через Docker Compose:

```bash
docker compose up -d --wait
```

2. Создайте файл `.env` в корне проекта (или в `blog-server/`):

```
DATABASE_URL=postgres://postgres:postgres@localhost:55432/blog_db
JWT_SECRET=your-super-secret-key-at-least-32-characters-long-here
```

## Сборка

```bash
# Весь workspace
cargo build --workspace

# Только сервер
cargo build --bin blog-server

# Только CLI
cargo build --bin blog-cli

# WASM-фронтенд
cd blog-wasm && wasm-pack build --target web
```

## Запуск

### Сервер

```bash
cargo run --bin blog-server
```

Сервер запустит:
- HTTP API на `http://localhost:8080`
- gRPC API на `localhost:50051`

Миграции применяются автоматически при старте.

### CLI-клиент

```bash
# Регистрация
cargo run --bin blog-cli -- register --username ivan --email ivan@example.com --password secret123

# Логин
cargo run --bin blog-cli -- login --username ivan --password secret123

# Создание поста
cargo run --bin blog-cli -- create --title "Мой первый пост" --content "Содержание поста"

# Получение поста
cargo run --bin blog-cli -- get --id 1

# Обновление поста
cargo run --bin blog-cli -- update --id 1 --title "Обновлённый заголовок" --content "Новое содержание"

# Удаление поста
cargo run --bin blog-cli -- delete --id 1

# Список постов
cargo run --bin blog-cli -- list --limit 20 --offset 0

# Использование gRPC
cargo run --bin blog-cli -- --grpc register --username ivan2 --email ivan2@example.com --password secret123
```

### WASM-фронтенд

```bash
cd blog-wasm
wasm-pack build --target web
# Запуск локального HTTP-сервера
python3 -m http.server 8000
```

Будет выглядеть так:

![WASM-фронтенд](./docs/wasm-frontend.png)


Откройте `http://localhost:8000` в браузере.

## Проверка через curl

```bash
# Регистрация
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"test","email":"test@example.com","password":"password123"}'

# Логин
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"test","password":"password123"}'

# Создание поста (подставьте токен из ответа логина)
TOKEN="your_jwt_token_here"
curl -X POST http://localhost:8080/api/posts \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"title":"Test Post","content":"Hello World"}'

# Список постов
curl http://localhost:8080/api/posts?limit=10&offset=0

# Получение поста
curl http://localhost:8080/api/posts/1

# Обновление поста
curl -X PUT http://localhost:8080/api/posts/1 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"title":"Updated Title","content":"Updated Content"}'

# Удаление поста
curl -X DELETE http://localhost:8080/api/posts/1 \
  -H "Authorization: Bearer $TOKEN"
```

## Переменные окружения

| Переменная     | Описание                            | Пример                                      |
|----------------|-------------------------------------|----------------------------------------------|
| `DATABASE_URL` | Строка подключения к PostgreSQL     | `postgres://postgres:postgres@localhost:55432/blog_db` |
| `JWT_SECRET`   | Секрет для подписи JWT (мин. 32 символа) | `my-super-secret-key-1234567890abcdef`  |
