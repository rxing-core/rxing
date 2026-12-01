# rxing-one-d-proc-derive

**Deprecated.** rxing no longer uses this crate. Use the `macro_rules!` macros that ship with
rxing instead:

| Old derive | Replacement |
|---|---|
| `#[derive(OneDReader)]` | `rxing::oned::impl_oned_reader!(MyReader);` |
| `#[derive(OneDReader, EANReader)]` | `rxing::oned::impl_upcean_reader!(MyReader);` |
| `#[derive(OneDWriter)]` | `rxing::oned::impl_oned_writer!(MyWriter);` |

The new macros work from outside the rxing crate and are versioned with it. The logic they used
to paste in is now available as plain functions: `rxing::oned::decode_with_rotation` and
`rxing::oned::encode_with_checks`.
