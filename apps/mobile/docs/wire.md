# The Phantom wire

One command (`dispatch`), two directions, one format: bincode.
Little-endian, fixed-width integers, `u64` length prefixes for strings
and vectors, `u32` variant indices for enums, `u8` for booleans and
option tags. JSON is refused at the command boundary.

Variant indices are a contract. Both sides must stay in lockstep:

- Rust side: `src-tauri/src/ipc/mod.rs` (declaration order)
- Render side: `ui/codec.js` (`REQUEST_KINDS`, `RESPONSE_KINDS`)

Both sides are pinned by golden byte arrays — Rust in
`src-tauri/src/ipc/tests.rs`, JavaScript in `ui/codec.test.js`. If the
frames drift, both suites fail.

## Requests (render layer -> core)

| Index | Variant          | Payload (in order)                       |
| ----- | ---------------- | ---------------------------------------- |
| 0     | GetTheme         | `dark: bool`                             |
| 1     | ListSpaces       | —                                        |
| 2     | CreateSpace      | `name: String`                           |
| 3     | RenameSpace      | `id: u64`, `name: String`                |
| 4     | DeleteSpace      | `id: u64`                                |
| 5     | OpenTab          | `space: u64`, `url: String`              |
| 6     | CloseTab         | `space: u64`, `tab: u64`                 |
| 7     | ActivateSpace    | `id: u64`                                |
| 8     | ActivateTab      | `space: u64`, `tab: u64`                 |
| 9     | SaveSession      | —                                        |
| 10    | ListFlags        | —                                        |
| 11    | SetFlag          | `key: u8`, `value: bool`                 |
| 12    | ResetFlag        | `key: u8`                                |
| 13    | SaveFormDraft    | `key: FormKey`, `fields: Vec<(str,str)>` |
| 14    | LoadFormDraft    | `key: FormKey`                           |
| 15    | ClearFormDrafts  | `space: Option<u64>`                     |
| 16    | DraftSummaries   | —                                        |

`FormKey` serializes as `space: u64`, `origin: String`, `form: String`
(the `SpaceId` newtype is transparent on the wire).

## Responses (core -> render layer)

| Index | Variant        | Payload (in order)              |
| ----- | -------------- | ------------------------------- |
| 0     | Theme          | `css: String`                   |
| 1     | Spaces         | `Vec<SpaceView>`                |
| 2     | Flags          | `Vec<FlagView>`                 |
| 3     | Draft          | `Option<FormDraft>`             |
| 4     | DraftSummaries | `Vec<OriginSummaryView>`        |
| 5     | DraftsCleared  | `count: u32`                    |
| 6     | Saved          | —                               |
| 7     | Ok             | —                               |
| 8     | Rejected       | `message: String`               |

View structs serialize field-by-field in declaration order:

- `SpaceView`: `id u64`, `name str`, `tabs Vec<TabView>`,
  `tab_count u32`, `active bool`
- `TabView`: `id u64`, `url str`, `title str`
- `FlagView`: `key u8`, `label str`, `description str`, `enabled bool`,
  `overridden bool`
- `FormDraft`: `fields Vec<(str, str)>`, `updated_at u64`
- `OriginSummaryView`: `origin str`, `drafts u32`, `updated_at u64`

## Carrier (render layer -> core)

Desktop webviews post the request as a raw octet-stream body: bincode
in, bincode out. The Android postMessage bridge carries strings only
— a raw body cannot reach the core there — so on Android the render
layer wraps the same bincode frame in one base64 string and the core
unwraps it before the budget gate and the decode (`decode_carrier` in
`src-tauri/src/ipc/frames.rs`). Any other JSON shape is refused at
the door. Responses are raw bytes on both platforms: the android
bridge fetches them back through the custom-protocol channel.

## Rules

1. New variants append at the end of the enum; indices never move.
2. Frame budget: 256 KiB, enforced before any decode — on the core
   before deserialization and on the render layer in `decodeResponse`,
   so both directions share one limit.
3. A `Rejected` message is display text, not a status code: the render
   layer paints it verbatim.
4. The theme crosses as one `--phantom-*` custom-property string; the
   render layer never invents a color or size.
5. Identifiers and counts cross as `u64`; the render layer reads them
   through JS `Number`, so magnitudes above 2^53 lose precision there.
   The core allocates ids far below that boundary and must keep doing
   so — a route that could exceed it must not ride this wire.
