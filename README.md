# TD2: sign-in service and protected pizzeria API

Two Rust services (axum, SQLite) in one Cargo workspace:

| Service        | Port | Role                                                                        |
| -------------- | ---- | --------------------------------------------------------------------------- |
| `auth-service` | 4000 | OAuth 2 client of Google. Stores users and their role, issues a signed JWT. |
| `task-service` | 3000 | Pizzeria orders API. Every `/orders` route requires a valid JWT.            |

In this project, the "tasks" of the lab subject are **pizza orders**.

```text
browser ── GET /login ──────► auth-service ── redirect ──► Google
browser ◄─ { "token": … } ─── auth-service ◄─ /callback ── Google
client  ── Authorization: Bearer <token> ──► task-service
```

## Setup

### 1. RSA keys

Keys are not committed. From this directory:

```bash
mkdir -p auth-service/keys task-service/keys
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out auth-service/keys/private.pem
openssl pkey -in auth-service/keys/private.pem -pubout -out task-service/keys/public.pem
```

The tests also read these two files, so generate them before `cargo test`.

### 2. Google OAuth client

In the [Google Cloud console](https://console.cloud.google.com/auth/clients):

1. configure the consent screen (External) and add your address to the test users;
2. create an OAuth client of type **Web application**;
3. set the redirect URI to `http://localhost:4000/callback`;
4. copy the client id and the client secret (the secret is only shown when it is created).

### 3. Environment

```bash
cp .env.example .env
```

| Variable               | Used by | Value                                    |
| ---------------------- | ------- | ---------------------------------------- |
| `JWT_PRIVATE_KEY_PATH` | auth    | absolute path to `private.pem`           |
| `JWT_PUBLIC_KEY_PATH`  | task    | absolute path to `public.pem`            |
| `JWT_ISSUER`           | both    | `http://localhost:4000`                  |
| `JWT_AUDIENCE`         | both    | `tasks-api`                              |
| `GOOGLE_CLIENT_ID`     | auth    | from the Google console                  |
| `GOOGLE_CLIENT_SECRET` | auth    | from the Google console, never committed |
| `GOOGLE_REDIRECT_URI`  | auth    | `http://localhost:4000/callback`         |
| `AUTH_PORT`            | auth    | optional, default `4000`                 |
| `PORT`                 | task    | optional, default `3000`                 |

## Run

Both commands from this directory (the databases `auth.db` and `pizzeria.db` are created where you run them), in two terminals:

```bash
cargo run -p auth-service
cargo run -p task-service
```

Tests:

```bash
cargo test
```

## Try it

1. Open `http://localhost:4000/login` in a browser (use `localhost`, not `127.0.0.1`) and sign in with Google.
2. Copy the `token` of the JSON answer. It is valid for 15 minutes.
3. Call the API:

```bash
TOKEN='paste-the-token-here'

curl -i http://localhost:3000/orders                                      # 401
curl -i http://localhost:3000/orders -H "Authorization: Bearer $TOKEN"    # 200

curl -i -X POST http://localhost:3000/orders -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' -d '{"pizza":"margherita","qty":2}'  # 201

# replace <id> with the id returned above: 403 for a user, 200 for an admin
curl -i -X PATCH http://localhost:3000/orders/<id> -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' -d '{"status":"ready"}'
```

## Routes

auth-service:

| Method | Path        | Description                                                     |
| ------ | ----------- | --------------------------------------------------------------- |
| GET    | `/login`    | Redirects to Google (authorization code flow, `state` and PKCE) |
| GET    | `/callback` | Exchanges the code, finds or creates the user, returns the JWT  |

task-service (API documentation on `http://localhost:3000/scalar`):

| Method | Path           | Description         |
| ------ | -------------- | ------------------- |
| GET    | `/orders`      | List visible orders |
| POST   | `/orders`      | Create an order     |
| GET    | `/orders/{id}` | Get one order       |
| PUT    | `/orders/{id}` | Replace an order    |
| PATCH  | `/orders/{id}` | Update part of it   |
| DELETE | `/orders/{id}` | Delete an order     |

## Authorization model

Roles (RBAC) combined with an ownership rule on each order (attribute-based).

Every order has an `owner`: the `sub` claim of the token that created it. It never comes from the request body or a parameter.

| Action                        | `user`          | `admin`       |
| ----------------------------- | --------------- | ------------- |
| Create an order               | yes, as owner   | yes, as owner |
| List orders                   | own orders only | all orders    |
| Read, update, delete          | own orders only | any order     |
| Change the status of an order | no (**403**)    | yes           |

Someone else's order answers **404**, not 403, so that its existence is not revealed.

New users get the role `user`. There is no route to promote someone; it is done in the database, and applies at the next sign-in:

```bash
sqlite3 auth.db "UPDATE users SET role='admin' WHERE email='someone@example.com'"
```

## Known limitations

- A token cannot be revoked: it stays valid, with its old role, until it expires (15 minutes).
- There is no refresh token: after 15 minutes, sign in again.
- `/callback` returns the token as JSON, which suits a lab but not a real front-end.
- Everything runs over plain HTTP on localhost.
- Orders created before ownership was added have an empty `owner`; only an admin sees them.

## JWT contract

The auth-service issues the token and the task-service verifies it. The two services never talk to each other directly: the signed token is the contract between them.

### Signing algorithm

The only accepted algorithm is **RS256**. The task-service never reads the algorithm from the token: it is fixed on the server side.

We chose RS256 (asymmetric) because only the auth-service holds the private key, so only it can issue tokens. The task-service only holds the public key, so if it is compromised, nobody can forge tokens with it. RS256 is also more widespread than EdDSA, which makes it more useful to learn.

### Claims

| Claim   | Type            | Required | Value                                          |
| ------- | --------------- | -------- | ---------------------------------------------- |
| `iss`   | string          | yes      | `http://localhost:4000` (auth-service address) |
| `aud`   | string          | yes      | `tasks-api`                                    |
| `sub`   | string          | yes      | internal id of the user                        |
| `exp`   | integer         | yes      | Unix timestamp in seconds, issue time + 15 min |
| `iat`   | integer         | yes      | Unix timestamp in seconds, issue time          |
| `roles` | array of string | no       | `user` and/or `admin` (empty if missing)       |

### Example

Header:

```json
{
  "alg": "RS256",
  "typ": "JWT"
}
```

Payload:

```json
{
  "iss": "http://localhost:4000",
  "sub": "u_8f3a",
  "aud": "tasks-api",
  "exp": 1796030100,
  "iat": 1796029200,
  "roles": ["user"]
}
```

Signature:

```text
RS256(base64url(header) + "." + base64url(payload), private key of the auth-service)
```

### Rejection rules

The task-service answers **401 Unauthorized** when:

- the `Authorization: Bearer <token>` header is missing or malformed;
- the signature is invalid or the algorithm is not RS256;
- `iss` or `aud` is wrong;
- the token is expired;
- a required claim is missing.

A valid token that is not allowed to do the requested action gets **403 Forbidden**.
