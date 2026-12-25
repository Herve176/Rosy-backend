# Rosy Rust Backend

Rosy is a JSON API for the customer catalogue, administrator article management, carts, orders, and payment records. It is built with Laravel for Rust 0.2 and serves both the Rosy customer Angular application and the administration dashboard.

## API overview

- Production API base URL: [`https://rosy.douxtelecom.com/api`](https://rosy.douxtelecom.com/api)
- Local API base URL: `http://localhost:8080/api`
- Public deployment health check: `GET /api/version` (returns the Laravel for Rust version; used by deployment health checks)
- All request and response bodies use JSON except multipart image uploads and public image responses.
- API amounts and prices are decimal strings, for example `"25.50"`. Do not convert them to JavaScript `Number` for arithmetic.

### Authentication and authorization

Registration (`POST /api/users`) and login (`POST /api/login`) return `{ "user": User, "token": "id.secret" }`. Send the returned token on protected API requests:

```http
Authorization: Bearer <id.secret>
```

Tokens are opaque bearer credentials. The secret is generated from operating-system randomness, stored as a bcrypt hash, and never included in the token table's JSON representation. Existing token rows remain valid until their stored expiration or revocation; changing the lifetime environment variables does not invalidate them.

Customer tokens default to 168 hours (7 days); administrator tokens default to 8 hours. An administrator's role is read from the database on each authenticated request. Registration/profile input cannot set `is_admin`; administrator access must be granted or removed through a trusted database operation. The HTTP API has no public role-management endpoint.

Logout is `POST /api/logout`. It revokes the presented token and returns `204`; without a valid token it keeps the existing successful `204` behavior. Expired tokens are rejected and deleted when presented. Expired rows are also purged when a new token is issued.

### Endpoints

| Method | Path | Access | Behavior / input |
| --- | --- | --- | --- |
| GET | `/api/version` | Public | Deployment health check: `{ "laravel": "..." }`. |
| POST | `/api/users` | Public; 5/minute | Register with `name`, `email`, `password`. |
| POST | `/api/login` | Public; 5/minute | Sign in with `email`, `password`. |
| POST | `/api/logout` | Optional bearer; 10/minute | Revoke the current bearer token. |
| GET | `/api/articles` | Public | List all stored articles. |
| GET | `/api/articles/{id}` | Public | Read one article. |
| POST | `/api/articles` | Administrator | Create with `name`, `description`, `price`, optional `image_url`. Owner is the authenticated administrator. |
| PUT | `/api/articles/{id}` | Administrator | Replace article fields using the create fields. |
| PATCH | `/api/articles/{id}` | Administrator | Partially update `name`, `description`, `price`, and/or `image_url`. |
| DELETE | `/api/articles/{id}` | Administrator | Delete an article. |
| GET | `/api/articles/{id}/images` | Public | List images ordered by `sort_order`. |
| POST | `/api/articles/{id}/images` | Administrator | Upload one multipart file named `image`; repeat for multiple images. |
| PUT | `/api/articles/{id}/images/{imageId}` | Administrator | Replace the selected image using multipart field `image`. |
| DELETE | `/api/articles/{id}/images/{imageId}` | Administrator | Delete an image; a new primary is selected when needed. |
| PATCH | `/api/articles/{id}/images/{imageId}/primary` | Administrator | Set the primary image and synchronize `image_url`. |
| PATCH | `/api/articles/{id}/images/reorder` | Administrator | Set order with `{"image_ids":[3,1,2]}`; IDs must be the complete article gallery. |
| POST / DELETE | `/api/articles/{id}/image` | Administrator | Legacy single-image endpoint; uploads/replaces or removes the primary gallery image. |
| GET | `/api/images/products/{filename}` | Public | Retrieve an optimized WebP or backward-compatible managed JPEG/PNG/WebP file. |
| GET | `/api/users/me` | Bearer | Read the current user. |
| PATCH | `/api/users/me` | Bearer | Update `name` and/or `email`. |
| GET | `/api/carts` | Bearer | List the current user's cart rows. |
| POST | `/api/carts` | Bearer | Add a row using `article_id` and positive `quantity`. |
| GET | `/api/carts/{id}` | Owner | Read a cart row. |
| PUT | `/api/carts/{id}` | Owner | Replace the cart row using `article_id` and `quantity`. |
| PATCH | `/api/carts/{id}` | Owner | Update `article_id` and/or `quantity`. |
| DELETE | `/api/carts/{id}` | Owner | Delete a cart row. |
| GET | `/api/orders` | Bearer | List the current user's orders. |
| POST | `/api/orders` | Bearer | Create an order from `cart_id`, `payment_method`, and optional `notes`. |
| GET | `/api/orders/{id}` | Owner | Read an order. |
| GET | `/api/payments` | Bearer | List payments belonging to the current user's orders. |
| POST | `/api/payments` | Bearer | Create one pending payment record using `order_id` and optional `comments`. Amount and payment method come from the order. |
| GET | `/api/payments/{id}` | Owner | Read a payment. |

`User` responses contain `id`, `name`, `email`, `is_admin`, `email_verified_at`, and timestamps. Password and remember-token fields are not serialized.

`Article` responses retain `id`, `user_id`, `name`, `description`, `price`, `image_url`, `published_at`, and timestamps, and include `images` ordered by `sort_order`. Gallery entries expose `id`, `url`, `thumbnail_url`, `is_primary`, and `sort_order`. `image_url` continues to point to the primary image for older clients. `Cart` responses contain `id`, `user_id`, `article_id`, `quantity`, `total_price`, and timestamps. `Order` responses contain `id`, `user_id`, `cart_id`, `status`, `payment_method`, `total_amount`, optional `notes`, and timestamps. `Payment` responses contain `id`, `order_id`, `payment_method`, `amount`, `currency`, `status`, `comments`, and timestamps. Monetary values are serialized as decimal strings.

### Validation and errors

- Invalid or missing input returns `422` with field-specific validation errors.
- Missing/invalid/expired authentication returns `401`; an authenticated non-administrator attempting article writes receives `403`.
- A resource not found for the authenticated owner returns `404`, preventing cross-user reads.
- A second order for the same cart or payment record for the same order returns `409`.
- Image content/dimension failures return `422`, image size failures return `413`, and an unknown image name returns `404`.
- Rate-limited requests return `429`; other framework errors retain their HTTP status and JSON error response.

The server controls article prices, cart totals, order totals, payment amount, and payment status. Checkout refreshes the cart total from the article's current database price. An order is unique per cart and a payment record is unique per order. No real payment provider or payment status transition is implemented.

### Article publication

`published_at` exists in the article table, but current public list/detail queries do not filter it, and current article inputs do not set it. Consequently, rows with `published_at = NULL` are currently returned publicly. Do not treat this field as a functioning draft/publish gate. A future dashboard workflow should expose an explicit administrator-only publish/unpublish action that sets/clears `published_at`; introducing a public filter would hide existing unpublished rows and must be treated as a documented API behavior change.

## CORS, tokens, and reverse proxies

Configure these values in the runtime environment (not in Rust source):

```dotenv
CORS_ALLOWED_ORIGINS=https://rosy-admin.vercel.app,https://rosy-iota-puce.vercel.app,http://localhost:4200,http://localhost:4201
API_TOKEN_TTL_HOURS=168
ADMIN_TOKEN_TTL_HOURS=8
PUBLIC_BASE_URL=https://rosy.douxtelecom.com
```

`CORS_ALLOWED_ORIGINS` accepts a comma-separated list of exact HTTP origins (scheme, hostname, optional port; no wildcard, path, credentials, query, or fragment). Production entries must use HTTPS, so production should set only the two Vercel origins; local/test may additionally set the two localhost origins. There is no unrestricted production default: when unset, production allows no cross-origin browser origins. Local/test environments default to `http://localhost:4200` and `http://localhost:4201`. CORS allows `Authorization` and `Content-Type`, supports browser preflight, and keeps credentialed CORS disabled. Angular clients should send bearer tokens and should not use cookie credentials.

`API_TOKEN_TTL_HOURS` and `ADMIN_TOKEN_TTL_HOURS` must be integers from 1 through 87,600 (ten years). New token lifetime is selected using the account's administrator flag at issue time. The existing bcrypt token hashes and expiration timestamps remain compatible.

Registration and login are already throttled at 5 requests/minute and logout at 10/minute. Laravel ignores forwarded headers unless the request peer is trusted. `TRUSTED_PROXIES` is an optional comma-separated set of proxy IP addresses/CIDRs; it is empty by default. With no trusted proxy, forwarded-header spoofing is prevented, but every request arriving through the same Nginx/Docker proxy shares its proxy IP rate-limit bucket.

For useful per-client rate limits behind Cloudflare Tunnel and Nginx:

1. Configure Nginx's real-IP module to trust only the actual `cloudflared` peer and Cloudflare's published proxy networks as appropriate, and use Cloudflare's client-IP header only from those trusted sources.
2. Overwrite (do not blindly append to) incoming `X-Forwarded-For` with the resolved `$remote_addr`, and set the forwarded host/protocol headers deliberately.
3. Set `TRUSTED_PROXIES` to the exact address/CIDR from which the API container receives Nginx traffic. Do not use `*` unless the API listener is network-isolated so only that proxy can connect.
4. Keep direct access to the application port restricted to the proxy path.

The repository does not contain the deployed Nginx or Cloudflare configuration, so the actual proxy peer addresses and path policies must be confirmed on the host. Do not trust `CF-Connecting-IP` or arbitrary client-supplied forwarding headers directly in the application.

Cloudflare Access or another edge policy must allow browser preflight and public API/image reads to reach the origin without an HTML login redirect. In particular, keep `/api/images/products/*` publicly readable and do not require browser cookies for bearer-protected API calls. Authorization remains enforced by this backend.

## Product image storage

Product image uploads accept one multipart file named `image` per request; the dashboard sends multiple selected files sequentially. The backend checks actual JPEG/PNG/WebP data, rejects SVG and malformed files, applies EXIF orientation, bounds decoded dimensions and processing concurrency, resizes to WebP, and creates a thumbnail. Random generated names and relative storage paths plus metadata are stored in MySQL; image bytes are not. Uploads and replacements write both files before the database transaction and remove new files if the transaction fails.

| Variable | Default | Purpose |
| --- | --- | --- |
| `PRODUCT_IMAGE_STORAGE_PATH` | `storage/app/product-images` | Writable persistent directory inside the application container; production uses `/app/storage/app/product-images`. |
| `PRODUCT_IMAGE_MAX_SIZE_MB` | `5` | Per-image maximum; currently constrained to `1..=16` MB by framework multipart limits. |
| `PRODUCT_IMAGE_MAX_COUNT` | `8` | Maximum images per article. |
| `PRODUCT_IMAGE_MAX_INPUT_DIMENSION` | `4096` | Maximum input width/height; decoded pixel area is capped at 16,777,216 pixels. |
| `PRODUCT_IMAGE_MAX_DIMENSION` | `1200` | Longest edge of the optimized WebP image. |
| `PRODUCT_IMAGE_THUMBNAIL_DIMENSION` | `400` | Longest edge of the generated WebP thumbnail. |
| `PRODUCT_IMAGE_WEBP_QUALITY` | `80` | WebP encoding quality from 0 to 100. |
| `PRODUCT_IMAGE_MAX_STORAGE_MB` | `2048` | Maximum generated-image directory usage. |
| `PUBLIC_BASE_URL` | `http://localhost:8080` | Public site origin used to construct `image_url`. Use the API's public HTTPS origin in production. |
| `PRODUCT_IMAGE_STORAGE_HOST_PATH` | `./storage/app/product-images` in Compose | Host directory mounted at `/app/storage/app/product-images`. |

For the Raspberry Pi, set `PRODUCT_IMAGE_STORAGE_HOST_PATH=/srv/storage/rosy/app/product-images`. Create the directory with ownership for the runtime UID `10001`, for example `sudo install -d -o 10001 -g 10001 -m 0750 /srv/storage/rosy/app/product-images`. Compose mounts it at `/app/storage/app/product-images`, matching `PRODUCT_IMAGE_STORAGE_PATH`. Do not remove or recreate this host directory during application updates.

The reverse proxy must allow a 5 MB image plus multipart overhead. In the Nginx `server` block for the API, configure `client_max_body_size 8m;`, then validate the full configuration before reloading. The application still independently enforces the configured per-file maximum.

If Cloudflare Access is enabled, add a public/bypass path policy for `/api/images/products/*`; ensure the public URL resolves to the same API origin and is not redirected to an access login page. The existing public `/api/articles/*` override may also cover the new article gallery routes, but it does not grant application authorization: the backend's administrator middleware must continue to protect every write. Keep cache behavior appropriate for generated immutable filenames.

## Local development and tests

Copy `.env.example` to `.env`, replace local-only database passwords, and start the local MySQL/API stack:

```sh
docker compose up --build
```

The app container runs migrations before starting. The Compose defaults are for local development only. For direct Rust development, run the app with its environment configured and build the frontend using `npm ci && npm run build`.

Tests use the framework's isolated in-memory SQLite database:

```sh
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked
npm run types:check
npm run check
```

The workflow builds/publishes a `linux/arm64` image after running `cargo test --locked`. No production Raspberry Pi database or MySQL-specific migration run was performed as part of this change.

## Docker deployment, migrations, and rollback

The runtime container runs as UID `10001`; grant it access to the configured persistent image mount. Set production variables in the deployment environment, including `APP_ENV=production`, `APP_DEBUG=false`, explicit HTTPS `CORS_ALLOWED_ORIGINS`, `PUBLIC_BASE_URL=https://rosy.douxtelecom.com`, `PRODUCT_IMAGE_STORAGE_HOST_PATH=/srv/storage/rosy/app/product-images`, and a carefully verified `TRUSTED_PROXIES` value. The included Compose file maps the host image directory to `/app/storage/app/product-images`; confirm the production deployment uses the same mapping before rollout.

New forward migrations create `article_images` (article foreign key with cascading row deletion, storage paths, URLs, order, primary flag and dimensions), widen cart/order/payment monetary columns to `DECIMAL(20,2)`, and add unique indexes on `orders.cart_id` and `payments.order_id`. Before deploying, check the existing database for duplicate checkout records:

```sql
SELECT cart_id, COUNT(*) FROM orders GROUP BY cart_id HAVING COUNT(*) > 1;
SELECT order_id, COUNT(*) FROM payments GROUP BY order_id HAVING COUNT(*) > 1;
```

Resolve any duplicates under an approved data-retention plan before running migrations; migrations are forward-only. Back up MySQL and `/srv/storage/rosy/app/product-images/` together, and include that directory in restore drills. Deploy the image only after taking the usual backups. Deployment order: prepare and verify the persistent directory and production environment; deploy the backend and run its migrations; confirm `/api/version`, CORS preflight, and a public image read; deploy the admin dashboard and test an authorized upload; then deploy the customer storefront and verify anonymous card/detail/cart rendering. Preserve the existing release/automatic rollback procedure; do not assume the schema migrations can be rolled back, and validate old-binary compatibility against a restored copy before relying on binary rollback.

The CI workflow publishes ARM64 images to GHCR. This README change does not push an image, alter the Raspberry Pi, change the live database, or edit live Nginx/Cloudflare configuration.

## Angular integration

Use the API base URL in an Angular environment configuration. Store the returned bearer token in the frontend's chosen secure session strategy and attach it to protected requests. For example:

```typescript
const headers = new HttpHeaders({
  Authorization: `Bearer ${token}`,
  'Content-Type': 'application/json',
});

this.http.get(`${apiBaseUrl}/users/me`, { headers });
```

Do not set `withCredentials`; CORS credentials are disabled. Configure `CORS_ALLOWED_ORIGINS` with `https://rosy-admin.vercel.app`, `https://rosy-iota-puce.vercel.app`, `http://localhost:4200`, and `http://localhost:4201` as appropriate for the deployment. Browser uploads must use `FormData` with the `image` field and let the browser set the multipart `Content-Type` boundary. Treat price/amount values as decimal strings for display or use a decimal arithmetic library if client-side arithmetic is needed; the server remains authoritative.

There is no OpenAPI generator currently wired into this Laravel for Rust application; this README is the maintained API reference.

## Repository hygiene

`.env` and other environment variants, build output, `node_modules`, IDE files, logs, database backups, and `storage/app/product-images/` are excluded from Git/Docker contexts. `package-lock.json` and `Cargo.lock` remain tracked for reproducible installs/builds.

## License

This project is distributed under the MIT license. See [LICENSE](./LICENSE).
