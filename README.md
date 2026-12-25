<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Catalogue deployment

Run `cargo test --locked` to exercise API requests against in-memory SQLite. The production binary uses MySQL. The ARM image workflow runs these tests before publishing.

Apply migrations before starting the new binary. The repository's Compose app command runs `./rosy-backend migrate --force` on startup. A standalone container needs the migration command separately. The migration adds `users.is_admin` with a default of false for existing and new accounts.

To grant access, verify the intended account ID and email with the owner, then use a trusted MySQL session. Replace both example values and confirm exactly one row changed.

```sql
UPDATE users SET is_admin = TRUE WHERE id = 123 AND email = 'owner@example.invalid';
```

Set the same flag to false to revoke access. Registration and profile updates cannot grant this permission. Sign-in and `GET /api/users/me` return the flag. Customer sign-in remains available.

- Public catalogue reads use `GET /api/articles` and `GET /api/articles/{id}`. All stored articles are listed.
- Only administrators can create, replace, patch or delete articles. Creation uses the authenticated account as owner. Client-supplied ownership fields are ignored.
- Send `name`, `description`, `price` (for example `"25.50"`) and an optional `image_url` on creation. Send `Accept: application/json` and a bearer token for writes.

Cloudflare Access can intercept requests before the API receives them. Verify anonymous catalogue reads return JSON and that browser preflight requests reach the API. A Cloudflare sign-in redirect cannot be resolved by changing API CORS headers.

## Store API

The API is mounted at `/api`. Register with `POST /api/users` using `name`, `email`, and `password`, or sign in with `POST /api/login` using `email` and `password`. Both return a bearer token. Send it on protected requests as `Authorization: Bearer <token>`.

Authenticated user endpoints:

- `GET /api/users/me` and `PATCH /api/users/me` for the current profile
- `POST /api/logout` to revoke the current token when supplied; it also succeeds without a token

Authenticated cart endpoints:

- `GET /api/carts` and `POST /api/carts` (`article_id`, `quantity`)
- `GET`, `PUT`, `PATCH`, and `DELETE /api/carts/{id}`

Authenticated order endpoints:

- `GET /api/orders`
- `POST /api/orders` (`cart_id`, `payment_method`, optional `notes`)
- `GET /api/orders/{id}`

Authenticated payment endpoints:

- `GET /api/payments`
- `POST /api/payments` (`order_id`, optional `comments`)
- `GET /api/payments/{id}`

Cart prices and order/payment amounts are calculated from stored data. Order and payment statuses are set by the server; a newly created payment remains `pending`. Payment processing is not integrated.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
