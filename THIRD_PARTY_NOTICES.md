# Third-party notices

The design follows [texrender](https://github.com/KevinWang15/texrender/tree/420daa2e77cf8956fee7f234d9878e75ae341c42) by Ke Wang (MIT).

## Bundled JavaScript

The unmodified classic browser bundle from [mermaid 13.0.0](https://www.npmjs.com/package/mermaid/v/13.0.0) is distributed under the [MIT license](assets/mermaid/LICENSE). See also [Mermaid's third-party notices](assets/mermaid/THIRD_PARTY_NOTICES). The upstream npm tarball integrity is pinned in `js/package-lock.json`.

## Bundled fonts

- Liberation Sans 2.1.5, regular, bold, italic and bold italic, from `fonts-liberation` 1:2.1.5-3. [SIL Open Font License 1.1](assets/fonts/Liberation-LICENSE.txt).
- Droid Sans Fallback Full, from `fonts-droid-fallback` 1:6.0.1r16-1.1build1. [Apache License 2.0](assets/fonts/Droid-LICENSE.txt).

## Rendering engine

- [QuickJS-NG](licenses/QuickJS-NG.txt) and [rquickjs](licenses/rquickjs.txt) (MIT).
- [resvg](licenses/resvg.txt) and [usvg](licenses/usvg.txt) (MIT or Apache 2.0).
- [tiny-skia](licenses/tiny-skia.txt) (BSD 3-Clause).

The exact Rust dependency versions are recorded in `Cargo.lock`.
