# JWT contract

The auth-service issues the token and the task-service verifies it. The two services never talk to each other directly: the signed token is the contract between them.

## Signing algorithm

The only accepted algorithm is **RS256**. The task-service never reads the algorithm from the token: it is fixed on the server side.

We chose RS256 (asymmetric) because only the auth-service holds the private key, so only it can issue tokens. The task-service only holds the public key, so if it is compromised, nobody can forge tokens with it. RS256 is also more widespread than EdDSA, which makes it more useful to learn.

## Claims

| Claim   | Type            | Required | Value                                          |
|---------|-----------------|----------|------------------------------------------------|
| `iss`   | string          | yes      | `http://localhost:4000` (auth-service address) |
| `aud`   | string          | yes      | `tasks-api`                                    |
| `sub`   | string          | yes      | internal id of the user                        |
| `exp`   | integer         | yes      | Unix timestamp in seconds, issue time + 15 min |
| `iat`   | integer         | yes      | Unix timestamp in seconds, issue time          |
| `roles` | array of string | no       | `user` and/or `admin` (empty if missing)       |

## Example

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

## Rejection rules

The task-service answers **401 Unauthorized** when:

- the `Authorization: Bearer <token>` header is missing or malformed;
- the signature is invalid or the algorithm is not RS256;
- `iss` or `aud` is wrong;
- the token is expired;
- a required claim is missing.

A valid token that is not allowed to do the requested action gets **403 Forbidden**.
