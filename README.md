# sw-isa-core

Core ISA description traits for the sw-langtools toolchain.

## Role

Foundation of the per-ISA description layer. Defines:

- `Architecture` -- the canonical ISA description trait (decode, encode,
  disassemble, plus type associations and constants).
- `AddressUnit` and `AddressType` -- address-arithmetic primitives that
  let word-addressed and byte-addressed ISAs coexist correctly.
- `Endian`, `FormatInfo`, `Length`, `RegisterId`, `Mnemonic` -- supporting
  traits and primitives.

Per-ISA crates (`sw-ibm1130-isa`, `sw-cor24-isa`, etc.) implement
`Architecture` for their concrete ISA type.

`#![no_std]`. No third-party deps in 0.x.

## Status

`0.1.0` skeleton. Trait surface from
[`gen-isa/docs/design.md`](https://github.com/sw-vibe-coding/gen-isa/blob/main/docs/design.md)
Sec 2. Methods are stubs; the surface is expected to evolve during IBM
1130 bring-up (`gen-isa` saga `foundation-and-1130-bringup`, steps 7-11).

## Sibling layout

Cross-crate deps assume sibling clones at `~/github/sw-langtools/`:

```
sw-langtools/
  sw-isa-core/      (this crate, no deps)
  sw-target-core/   (depends on this)
  sw-tir/           (no deps on this)
  sw-tir-opt/       (depends on sw-tir)
  sw-codegen-core/  (depends on this + sw-target-core + sw-tir)
```

Other consumers (per-ISA crates) live in `sw-comp-history/` and `sw-embed/`.

## License

MIT.
