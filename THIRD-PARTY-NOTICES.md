# Third-Party Notices

This notice accompanies the PQ Reader preview build. It records the upstream projects and package licenses used by this checkout. The inventory includes JavaScript packages reported by pnpm and all Rust packages resolved by Cargo, including build-time and target-specific packages in the lockfile.

## Project licenses and lineage

- PQ Reader source license: MIT. Copyright (c) 2026 Neilooo and Copyright (c) 2026 Jakob Aungiers. See `LICENSE`.
- PQ Reader uses the MD Reader interface shell and Parquet processing adapted from Fast Parquet Viewer. The original MIT notices are retained.
- The application uses Tauri 2, Vue 3, Apache Arrow, Apache Parquet, rust_xlsxwriter, and other open-source packages listed below.

## Redistribution

Redistribution of this preview build must retain the project `LICENSE` file and this notice. Each dependency remains under its own license. This file records the license identifier and upstream reference for every resolved package. It is an inventory and does not replace any upstream license text required by a dependency.

## JavaScript packages reported by pnpm

| Package | Version(s) | License | Homepage |
| --- | --- | --- | --- |
| `@babel/helper-string-parser` | 7.29.7 | MIT | https://babel.dev/docs/en/next/babel-helper-string-parser |
| `@babel/helper-validator-identifier` | 7.29.7 | MIT | https://github.com/babel/babel#readme |
| `@babel/parser` | 7.29.7 | MIT | https://babel.dev/docs/en/next/babel-parser |
| `@babel/types` | 7.29.7 | MIT | https://babel.dev/docs/en/next/babel-types |
| `@esbuild/win32-x64` | 0.25.12 | MIT | https://github.com/evanw/esbuild#readme |
| `@eslint-community/eslint-utils` | 4.9.1 | MIT | https://github.com/eslint-community/eslint-utils#readme |
| `@eslint-community/regexpp` | 4.12.2 | MIT | https://github.com/eslint-community/regexpp#readme |
| `@eslint/config-array` | 0.23.5 | Apache-2.0 | https://github.com/eslint/rewrite/tree/main/packages/config-array#readme |
| `@eslint/config-helpers` | 0.6.0 | Apache-2.0 | https://github.com/eslint/rewrite/tree/main/packages/config-helpers#readme |
| `@eslint/core` | 1.2.1 | Apache-2.0 | https://github.com/eslint/rewrite/tree/main/packages/core#readme |
| `@eslint/js` | 10.0.1 | MIT | https://eslint.org |
| `@eslint/object-schema` | 3.0.5 | Apache-2.0 | https://github.com/eslint/rewrite/tree/main/packages/object-schema#readme |
| `@eslint/plugin-kit` | 0.7.2 | Apache-2.0 | https://github.com/eslint/rewrite/tree/main/packages/plugin-kit#readme |
| `@humanfs/core` | 0.19.2 | Apache-2.0 | https://github.com/humanwhocodes/humanfs#readme |
| `@humanfs/node` | 0.16.8 | Apache-2.0 | https://github.com/humanwhocodes/humanfs#readme |
| `@humanfs/types` | 0.15.0 | Apache-2.0 | https://github.com/humanwhocodes/humanfs#readme |
| `@humanwhocodes/module-importer` | 1.0.1 | Apache-2.0 | https://github.com/humanwhocodes/module-importer#readme |
| `@humanwhocodes/retry` | 0.4.3 | Apache-2.0 | https://github.com/humanwhocodes/retry#readme |
| `@intlify/core-base` | 11.4.6 | MIT | https://github.com/intlify/vue-i18n/tree/master/packages/core-base#readme |
| `@intlify/devtools-types` | 11.4.6 | MIT | https://github.com/intlify/vue-i18n/tree/master/packages/devtools-types#readme |
| `@intlify/message-compiler` | 11.4.6 | MIT | https://github.com/intlify/vue-i18n/tree/master/packages/message-compiler#readme |
| `@intlify/shared` | 11.4.6 | MIT | https://github.com/intlify/vue-i18n/tree/master/packages/shared#readme |
| `@jridgewell/sourcemap-codec` | 1.5.5 | MIT | https://github.com/jridgewell/sourcemaps/tree/main/packages/sourcemap-codec |
| `@rollup/rollup-win32-x64-gnu` | 4.62.2 | MIT | https://rollupjs.org/ |
| `@rollup/rollup-win32-x64-msvc` | 4.62.2 | MIT | https://rollupjs.org/ |
| `@tauri-apps/api` | 2.11.1 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri#readme |
| `@tauri-apps/cli` | 2.11.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri#readme |
| `@tauri-apps/cli-win32-x64-msvc` | 2.11.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri#readme |
| `@tauri-apps/plugin-dialog` | 2.7.1 | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace#readme |
| `@tauri-apps/plugin-opener` | 2.5.4 | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace#readme |
| `@tauri-apps/plugin-store` | 2.4.4 | MIT OR Apache-2.0 | https://github.com/tauri-apps/plugins-workspace#readme |
| `@types/esrecurse` | 4.3.1 | MIT | https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/esrecurse |
| `@types/estree` | 1.0.9 | MIT | https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/estree |
| `@types/json-schema` | 7.0.15 | MIT | https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/json-schema |
| `@typescript-eslint/eslint-plugin` | 8.62.0 | MIT | https://typescript-eslint.io/packages/eslint-plugin |
| `@typescript-eslint/parser` | 8.62.0 | MIT | https://typescript-eslint.io/packages/parser |
| `@typescript-eslint/project-service` | 8.62.0 | MIT | https://typescript-eslint.io |
| `@typescript-eslint/scope-manager` | 8.62.0 | MIT | https://typescript-eslint.io/packages/scope-manager |
| `@typescript-eslint/tsconfig-utils` | 8.62.0 | MIT | https://typescript-eslint.io |
| `@typescript-eslint/type-utils` | 8.62.0 | MIT | https://typescript-eslint.io |
| `@typescript-eslint/types` | 8.62.0 | MIT | https://typescript-eslint.io |
| `@typescript-eslint/typescript-estree` | 8.62.0 | MIT | https://typescript-eslint.io/packages/typescript-estree |
| `@typescript-eslint/utils` | 8.62.0 | MIT | https://typescript-eslint.io/packages/utils |
| `@typescript-eslint/visitor-keys` | 8.62.0 | MIT | https://typescript-eslint.io |
| `@vitejs/plugin-vue` | 5.2.4 | MIT | https://github.com/vitejs/vite-plugin-vue/tree/main/packages/plugin-vue#readme |
| `@volar/language-core` | 2.4.15 | MIT | https://github.com/volarjs/volar.js#readme |
| `@volar/source-map` | 2.4.15 | MIT | https://github.com/volarjs/volar.js#readme |
| `@volar/typescript` | 2.4.15 | MIT | https://github.com/volarjs/volar.js#readme |
| `@vue/compiler-core` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/compiler-core#readme |
| `@vue/compiler-dom` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/compiler-dom#readme |
| `@vue/compiler-sfc` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/compiler-sfc#readme |
| `@vue/compiler-ssr` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/compiler-ssr#readme |
| `@vue/compiler-vue2` | 2.7.16 | MIT | https://github.com/vuejs/vue/tree/dev/packages/vue-template-compiler#readme |
| `@vue/devtools-api` | 6.6.4 | MIT | https://github.com/vuejs/vue-devtools#readme |
| `@vue/language-core` | 2.2.12 | MIT | https://github.com/vuejs/language-tools#readme |
| `@vue/reactivity` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/reactivity#readme |
| `@vue/runtime-core` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/runtime-core#readme |
| `@vue/runtime-dom` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/runtime-dom#readme |
| `@vue/server-renderer` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/server-renderer#readme |
| `@vue/shared` | 3.5.38 | MIT | https://github.com/vuejs/core/tree/main/packages/shared#readme |
| `acorn` | 8.17.0 | MIT | https://github.com/acornjs/acorn |
| `acorn-jsx` | 5.3.2 | MIT | https://github.com/acornjs/acorn-jsx |
| `ajv` | 6.15.0 | MIT | https://github.com/ajv-validator/ajv |
| `alien-signals` | 1.0.13 | MIT | https://github.com/johnsoncodehk/signals#readme |
| `balanced-match` | 1.0.2, 4.0.4 | MIT | https://github.com/juliangruber/balanced-match#readme |
| `boolbase` | 1.0.0 | ISC | https://github.com/fb55/boolbase |
| `brace-expansion` | 2.1.1, 5.0.6 | MIT | https://github.com/juliangruber/brace-expansion#readme |
| `cross-spawn` | 7.0.6 | MIT | https://github.com/moxystudio/node-cross-spawn |
| `cssesc` | 3.0.0 | MIT | https://mths.be/cssesc |
| `csstype` | 3.2.3 | MIT | https://github.com/frenic/csstype#readme |
| `de-indent` | 1.0.2 | MIT | https://github.com/yyx990803/de-indent#readme |
| `debug` | 4.4.3 | MIT | https://github.com/debug-js/debug#readme |
| `deep-is` | 0.1.4 | MIT | https://github.com/thlorenz/deep-is#readme |
| `entities` | 7.0.1 | BSD-2-Clause | https://github.com/fb55/entities#readme |
| `esbuild` | 0.25.12 | MIT | https://github.com/evanw/esbuild#readme |
| `escape-string-regexp` | 4.0.0 | MIT | https://github.com/sindresorhus/escape-string-regexp#readme |
| `eslint` | 10.5.0 | MIT | https://eslint.org |
| `eslint-plugin-vue` | 10.9.2 | MIT | https://eslint.vuejs.org |
| `eslint-scope` | 9.1.2 | BSD-2-Clause | https://github.com/eslint/js/blob/main/packages/eslint-scope/README.md |
| `eslint-visitor-keys` | 3.4.3, 5.0.1 | Apache-2.0 | https://github.com/eslint/js/blob/main/packages/eslint-visitor-keys/README.md |
| `espree` | 11.2.0 | BSD-2-Clause | https://github.com/eslint/js/blob/main/packages/espree/README.md |
| `esquery` | 1.7.0 | BSD-3-Clause | https://github.com/estools/esquery/ |
| `esrecurse` | 4.3.0 | BSD-2-Clause | https://github.com/estools/esrecurse |
| `estraverse` | 5.3.0 | BSD-2-Clause | https://github.com/estools/estraverse |
| `estree-walker` | 2.0.2 | MIT | https://github.com/Rich-Harris/estree-walker#readme |
| `esutils` | 2.0.3 | BSD-2-Clause | https://github.com/estools/esutils |
| `fast-deep-equal` | 3.1.3 | MIT | https://github.com/epoberezkin/fast-deep-equal#readme |
| `fast-json-stable-stringify` | 2.1.0 | MIT | https://github.com/epoberezkin/fast-json-stable-stringify |
| `fast-levenshtein` | 2.0.6 | MIT | https://github.com/hiddentao/fast-levenshtein#readme |
| `fdir` | 6.5.0 | MIT | https://github.com/thecodrr/fdir#readme |
| `file-entry-cache` | 8.0.0 | MIT | https://github.com/jaredwray/file-entry-cache#readme |
| `find-up` | 5.0.0 | MIT | https://github.com/sindresorhus/find-up#readme |
| `flat-cache` | 4.0.1 | MIT | https://github.com/jaredwray/flat-cache#readme |
| `flatted` | 3.4.2 | ISC | https://github.com/WebReflection/flatted#readme |
| `glob-parent` | 6.0.2 | ISC | https://github.com/gulpjs/glob-parent#readme |
| `he` | 1.2.0 | MIT | https://mths.be/he |
| `ignore` | 5.3.2, 7.0.5 | MIT | https://github.com/kaelzhang/node-ignore#readme |
| `imurmurhash` | 0.1.4 | MIT | https://github.com/jensyt/imurmurhash-js |
| `is-extglob` | 2.1.1 | MIT | https://github.com/jonschlinkert/is-extglob |
| `is-glob` | 4.0.3 | MIT | https://github.com/micromatch/is-glob |
| `isexe` | 2.0.0 | ISC | https://github.com/isaacs/isexe#readme |
| `json-buffer` | 3.0.1 | MIT | https://github.com/dominictarr/json-buffer |
| `json-schema-traverse` | 0.4.1 | MIT | https://github.com/epoberezkin/json-schema-traverse#readme |
| `json-stable-stringify-without-jsonify` | 1.0.1 | MIT | https://github.com/samn/json-stable-stringify |
| `keyv` | 4.5.4 | MIT | https://github.com/jaredwray/keyv |
| `levn` | 0.4.1 | MIT | https://github.com/gkz/levn |
| `locate-path` | 6.0.0 | MIT | https://github.com/sindresorhus/locate-path#readme |
| `magic-string` | 0.30.21 | MIT | https://github.com/Rich-Harris/magic-string#readme |
| `minimatch` | 10.2.5 | BlueOak-1.0.0 | https://github.com/isaacs/minimatch#readme |
| `minimatch` | 9.0.9 | ISC | https://github.com/isaacs/minimatch#readme |
| `ms` | 2.1.3 | MIT | https://github.com/vercel/ms#readme |
| `muggle-string` | 0.4.1 | MIT | https://github.com/johnsoncodehk/muggle-string#readme |
| `nanoid` | 3.3.15 | MIT | https://github.com/ai/nanoid#readme |
| `natural-compare` | 1.4.0 | MIT | https://github.com/litejs/natural-compare-lite#readme |
| `nth-check` | 2.1.1 | BSD-2-Clause | https://github.com/fb55/nth-check |
| `optionator` | 0.9.4 | MIT | https://github.com/gkz/optionator |
| `p-limit` | 3.1.0 | MIT | https://github.com/sindresorhus/p-limit#readme |
| `p-locate` | 5.0.0 | MIT | https://github.com/sindresorhus/p-locate#readme |
| `path-browserify` | 1.0.1 | MIT | https://github.com/browserify/path-browserify |
| `path-exists` | 4.0.0 | MIT | https://github.com/sindresorhus/path-exists#readme |
| `path-key` | 3.1.1 | MIT | https://github.com/sindresorhus/path-key#readme |
| `picocolors` | 1.1.1 | ISC | https://github.com/alexeyraspopov/picocolors#readme |
| `picomatch` | 4.0.4 | MIT | https://github.com/micromatch/picomatch |
| `postcss` | 8.5.15 | MIT | https://postcss.org/ |
| `postcss-selector-parser` | 7.1.4 | MIT | https://github.com/postcss/postcss-selector-parser |
| `prelude-ls` | 1.2.1 | MIT | http://preludels.com |
| `prettier` | 3.8.4 | MIT | https://prettier.io |
| `punycode` | 2.3.1 | MIT | https://mths.be/punycode |
| `rollup` | 4.62.2 | MIT | https://rollupjs.org/ |
| `semver` | 7.8.5 | ISC | https://github.com/npm/node-semver#readme |
| `shebang-command` | 2.0.0 | MIT | https://github.com/kevva/shebang-command#readme |
| `shebang-regex` | 3.0.0 | MIT | https://github.com/sindresorhus/shebang-regex#readme |
| `source-map-js` | 1.2.1 | BSD-3-Clause | https://github.com/7rulnik/source-map-js |
| `tinyglobby` | 0.2.17 | MIT | https://superchupu.dev/tinyglobby |
| `ts-api-utils` | 2.5.0 | MIT | https://github.com/JoshuaKGoldberg/ts-api-utils#readme |
| `type-check` | 0.4.0 | MIT | https://github.com/gkz/type-check |
| `typescript` | 5.9.3 | Apache-2.0 | https://www.typescriptlang.org/ |
| `uri-js` | 4.4.1 | BSD-2-Clause | https://github.com/garycourt/uri-js |
| `util-deprecate` | 1.0.2 | MIT | https://github.com/TooTallNate/util-deprecate |
| `vite` | 6.4.3 | MIT | https://vite.dev |
| `vscode-uri` | 3.1.0 | MIT | https://github.com/microsoft/vscode-uri#readme |
| `vue` | 3.5.38 | MIT | https://vuejs.org/ |
| `vue-eslint-parser` | 10.4.1 | MIT | https://github.com/vuejs/vue-eslint-parser#readme |
| `vue-i18n` | 11.4.6 | MIT | https://github.com/intlify/vue-i18n/tree/master/packages/vue-i18n#readme |
| `vue-tsc` | 2.2.12 | MIT | https://github.com/vuejs/language-tools#readme |
| `which` | 2.0.2 | ISC | https://github.com/isaacs/node-which#readme |
| `word-wrap` | 1.2.5 | MIT | https://github.com/jonschlinkert/word-wrap |
| `xml-name-validator` | 4.0.0 | Apache-2.0 | https://github.com/jsdom/xml-name-validator#readme |
| `yaml` | 2.9.0 | ISC | https://eemeli.org/yaml/ |
| `yocto-queue` | 0.1.0 | MIT | https://github.com/sindresorhus/yocto-queue#readme |

## Rust packages resolved by Cargo

| Package | Version | License | Repository/Homepage |
| --- | --- | --- | --- |
| `adler2` | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | https://github.com/oyvindln/adler2 |
| `ahash` | 0.8.17 | MIT OR Apache-2.0 | https://github.com/tkaitchuck/ahash |
| `aho-corasick` | 1.1.4 | Unlicense OR MIT | https://github.com/BurntSushi/aho-corasick |
| `alloc-no-stdlib` | 2.0.4 | BSD-3-Clause | https://github.com/dropbox/rust-alloc-no-stdlib |
| `alloc-stdlib` | 0.2.4 | BSD-3-Clause | https://github.com/dropbox/rust-alloc-no-stdlib |
| `android_system_properties` | 0.1.5 | MIT/Apache-2.0 | https://github.com/nical/android_system_properties |
| `anyhow` | 1.0.102 | MIT OR Apache-2.0 | https://github.com/dtolnay/anyhow |
| `arrow` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-arith` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-array` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-buffer` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-cast` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-data` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-ipc` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-ord` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-row` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-schema` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-select` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `arrow-string` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `async-broadcast` | 0.7.2 | MIT OR Apache-2.0 | https://github.com/smol-rs/async-broadcast |
| `async-channel` | 2.5.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-channel |
| `async-executor` | 1.14.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-executor |
| `async-io` | 2.6.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-io |
| `async-lock` | 3.4.2 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-lock |
| `async-process` | 2.5.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-process |
| `async-recursion` | 1.1.1 | MIT OR Apache-2.0 | https://github.com/dcchut/async-recursion |
| `async-signal` | 0.2.14 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-signal |
| `async-task` | 4.7.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-task |
| `async-trait` | 0.1.89 | MIT OR Apache-2.0 | https://github.com/dtolnay/async-trait |
| `atk` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `atk-sys` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `atoi` | 2.0.0 | MIT | https://github.com/pacman82/atoi-rs |
| `atomic-waker` | 1.1.2 | Apache-2.0 OR MIT | https://github.com/smol-rs/atomic-waker |
| `autocfg` | 1.5.1 | Apache-2.0 OR MIT | https://github.com/cuviper/autocfg |
| `base64` | 0.21.7 | MIT OR Apache-2.0 | https://github.com/marshallpierce/rust-base64 |
| `base64` | 0.22.1 | MIT OR Apache-2.0 | https://github.com/marshallpierce/rust-base64 |
| `bit-set` | 0.8.0 | Apache-2.0 OR MIT | https://github.com/contain-rs/bit-set |
| `bit-vec` | 0.8.0 | Apache-2.0 OR MIT | https://github.com/contain-rs/bit-vec |
| `bitflags` | 1.3.2 | MIT/Apache-2.0 | https://github.com/bitflags/bitflags |
| `bitflags` | 2.13.0 | MIT OR Apache-2.0 | https://github.com/bitflags/bitflags |
| `block-buffer` | 0.10.4 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils |
| `block2` | 0.6.2 | MIT | https://github.com/madsmtm/objc2 |
| `blocking` | 1.6.2 | Apache-2.0 OR MIT | https://github.com/smol-rs/blocking |
| `brotli` | 7.0.0 | BSD-3-Clause AND MIT | https://github.com/dropbox/rust-brotli |
| `brotli` | 8.0.4 | BSD-3-Clause AND MIT | https://github.com/dropbox/rust-brotli |
| `brotli-decompressor` | 4.0.3 | BSD-3-Clause/MIT | https://github.com/dropbox/rust-brotli-decompressor |
| `brotli-decompressor` | 5.0.3 | BSD-3-Clause/MIT | https://github.com/dropbox/rust-brotli-decompressor |
| `bs58` | 0.5.1 | MIT/Apache-2.0 | https://github.com/Nullus157/bs58-rs |
| `bumpalo` | 3.20.3 | MIT OR Apache-2.0 | https://github.com/fitzgen/bumpalo |
| `bytemuck` | 1.25.0 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck |
| `byteorder` | 1.5.0 | Unlicense OR MIT | https://github.com/BurntSushi/byteorder |
| `bytes` | 1.12.0 | MIT | https://github.com/tokio-rs/bytes |
| `cairo-rs` | 0.18.5 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `cairo-sys-rs` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `camino` | 1.2.3 | MIT OR Apache-2.0 | https://github.com/camino-rs/camino |
| `cargo_metadata` | 0.19.2 | MIT | https://github.com/oli-obk/cargo_metadata |
| `cargo_toml` | 0.22.3 | Apache-2.0 OR MIT | https://gitlab.com/lib.rs/cargo_toml |
| `cargo-platform` | 0.1.9 | MIT OR Apache-2.0 | https://github.com/rust-lang/cargo |
| `cc` | 1.2.65 | MIT OR Apache-2.0 | https://github.com/rust-lang/cc-rs |
| `cesu8` | 1.1.0 | Apache-2.0/MIT | https://github.com/emk/cesu8-rs |
| `cfb` | 0.7.3 | MIT | https://github.com/mdsteele/rust-cfb |
| `cfg_aliases` | 0.2.2 | MIT | https://github.com/katharostech/cfg_aliases |
| `cfg-expr` | 0.15.8 | MIT OR Apache-2.0 | https://github.com/EmbarkStudios/cfg-expr |
| `cfg-if` | 1.0.4 | MIT OR Apache-2.0 | https://github.com/rust-lang/cfg-if |
| `chrono` | 0.4.45 | MIT OR Apache-2.0 | https://github.com/chronotope/chrono |
| `combine` | 4.6.7 | MIT | https://github.com/Marwes/combine |
| `concurrent-queue` | 2.5.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/concurrent-queue |
| `const-random` | 0.1.20 | MIT OR Apache-2.0 | https://github.com/tkaitchuck/constrandom |
| `const-random-macro` | 0.1.18 | MIT OR Apache-2.0 | https://github.com/tkaitchuck/constrandom |
| `constant_time_eq` | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | https://codeberg.org/cesarb/constant_time_eq |
| `cookie` | 0.18.1 | MIT OR Apache-2.0 | https://github.com/SergioBenitez/cookie-rs |
| `core-foundation` | 0.10.1 | MIT OR Apache-2.0 | https://github.com/servo/core-foundation-rs |
| `core-foundation-sys` | 0.8.7 | MIT OR Apache-2.0 | https://github.com/servo/core-foundation-rs |
| `core-graphics` | 0.25.0 | MIT OR Apache-2.0 | https://github.com/servo/core-foundation-rs |
| `core-graphics-types` | 0.2.0 | MIT OR Apache-2.0 | https://github.com/servo/core-foundation-rs |
| `cpufeatures` | 0.2.17 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils |
| `crc32fast` | 1.5.0 | MIT OR Apache-2.0 | https://github.com/srijs/rust-crc32fast |
| `crossbeam-channel` | 0.5.15 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam |
| `crossbeam-utils` | 0.8.21 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam |
| `crunchy` | 0.2.4 | MIT | https://github.com/eira-fransham/crunchy |
| `crypto-common` | 0.1.7 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits |
| `cssparser` | 0.36.0 | MPL-2.0 | https://github.com/servo/rust-cssparser |
| `cssparser-macros` | 0.6.1 | MPL-2.0 | https://github.com/servo/rust-cssparser |
| `ctor` | 0.8.0 | Apache-2.0 OR MIT | https://github.com/mmastrac/rust-ctor |
| `ctor-proc-macro` | 0.0.7 | Apache-2.0 OR MIT | https://github.com/mmastrac/rust-ctor |
| `darling` | 0.23.0 | MIT | https://github.com/TedDriggs/darling |
| `darling_core` | 0.23.0 | MIT | https://github.com/TedDriggs/darling |
| `darling_macro` | 0.23.0 | MIT | https://github.com/TedDriggs/darling |
| `dbus` | 0.9.11 | Apache-2.0/MIT | https://github.com/diwic/dbus-rs |
| `deranged` | 0.5.8 | MIT OR Apache-2.0 | https://github.com/jhpratt/deranged |
| `derive_more` | 2.1.1 | MIT | https://github.com/JelteF/derive_more |
| `derive_more-impl` | 2.1.1 | MIT | https://github.com/JelteF/derive_more |
| `digest` | 0.10.7 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits |
| `dirs` | 6.0.0 | MIT OR Apache-2.0 | https://github.com/soc/dirs-rs |
| `dirs-sys` | 0.5.0 | MIT OR Apache-2.0 | https://github.com/dirs-dev/dirs-sys-rs |
| `dispatch2` | 0.3.1 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `displaydoc` | 0.2.6 | MIT OR Apache-2.0 | https://github.com/yaahc/displaydoc |
| `dlopen2` | 0.8.2 | MIT | https://github.com/OpenByteDev/dlopen2 |
| `dlopen2_derive` | 0.4.3 | MIT | https://github.com/OpenByteDev/dlopen2 |
| `dom_query` | 0.27.0 | MIT | https://github.com/niklak/dom_query |
| `dpi` | 0.1.2 | Apache-2.0 AND MIT | https://github.com/rust-windowing/winit |
| `dtoa` | 1.0.11 | MIT OR Apache-2.0 | https://github.com/dtolnay/dtoa |
| `dtoa-short` | 0.3.5 | MPL-2.0 | https://github.com/upsuper/dtoa-short |
| `dtor` | 0.3.0 | Apache-2.0 OR MIT | https://github.com/mmastrac/rust-ctor |
| `dtor-proc-macro` | 0.0.6 | Apache-2.0 OR MIT | https://github.com/mmastrac/rust-ctor |
| `dunce` | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | https://gitlab.com/kornelski/dunce |
| `dyn-clone` | 1.0.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/dyn-clone |
| `embed_plist` | 1.2.2 | MIT OR Apache-2.0 | https://github.com/nvzqz/embed-plist-rs |
| `embed-resource` | 3.0.9 | MIT | https://github.com/nabijaczleweli/rust-embed-resource |
| `endi` | 1.1.1 | MIT | https://github.com/zeenix/endi |
| `enumflags2` | 0.7.12 | MIT OR Apache-2.0 | https://github.com/meithecatte/enumflags2 |
| `enumflags2_derive` | 0.7.12 | MIT OR Apache-2.0 | https://github.com/meithecatte/enumflags2 |
| `equivalent` | 1.0.2 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/equivalent |
| `erased-serde` | 0.4.10 | MIT OR Apache-2.0 | https://github.com/dtolnay/erased-serde |
| `errno` | 0.3.14 | MIT OR Apache-2.0 | https://github.com/lambda-fairy/rust-errno |
| `event-listener` | 5.4.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/event-listener |
| `event-listener-strategy` | 0.5.4 | Apache-2.0 OR MIT | https://github.com/smol-rs/event-listener-strategy |
| `fastrand` | 2.4.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/fastrand |
| `fdeflate` | 0.3.7 | MIT OR Apache-2.0 | https://github.com/image-rs/fdeflate |
| `field-offset` | 0.3.6 | MIT OR Apache-2.0 | https://github.com/Diggsey/rust-field-offset |
| `find-msvc-tools` | 0.1.9 | MIT OR Apache-2.0 | https://github.com/rust-lang/cc-rs |
| `flatbuffers` | 24.12.23 | Apache-2.0 | https://github.com/google/flatbuffers |
| `flate2` | 1.1.9 | MIT OR Apache-2.0 | https://github.com/rust-lang/flate2-rs |
| `fnv` | 1.0.7 | Apache-2.0 / MIT | https://github.com/servo/rust-fnv |
| `foldhash` | 0.2.0 | Zlib | https://github.com/orlp/foldhash |
| `foreign-types` | 0.5.0 | MIT/Apache-2.0 | https://github.com/sfackler/foreign-types |
| `foreign-types-macros` | 0.2.3 | MIT/Apache-2.0 | https://github.com/sfackler/foreign-types |
| `foreign-types-shared` | 0.3.1 | MIT/Apache-2.0 | https://github.com/sfackler/foreign-types |
| `form_urlencoded` | 1.2.2 | MIT OR Apache-2.0 | https://github.com/servo/rust-url |
| `futures-channel` | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-core` | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-executor` | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-io` | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-lite` | 2.6.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/futures-lite |
| `futures-macro` | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-sink` | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-task` | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-util` | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `gdk` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `gdk-pixbuf` | 0.18.5 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `gdk-pixbuf-sys` | 0.18.0 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `gdk-sys` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `gdkwayland-sys` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `gdkx11` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `gdkx11-sys` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `generic-array` | 0.14.7 | MIT | https://github.com/fizyk20/generic-array.git |
| `getrandom` | 0.2.17 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom |
| `getrandom` | 0.3.4 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom |
| `getrandom` | 0.4.3 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom |
| `gio` | 0.18.4 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `gio-sys` | 0.18.1 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `glib` | 0.18.5 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `glib-macros` | 0.18.5 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `glib-sys` | 0.18.1 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `glob` | 0.3.3 | MIT OR Apache-2.0 | https://github.com/rust-lang/glob |
| `gobject-sys` | 0.18.0 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `gtk` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `gtk-sys` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `gtk3-macros` | 0.18.2 | MIT | https://github.com/gtk-rs/gtk3-rs |
| `half` | 2.7.1 | MIT OR Apache-2.0 | https://github.com/VoidStarKat/half-rs |
| `hashbrown` | 0.12.3 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown |
| `hashbrown` | 0.15.5 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown |
| `hashbrown` | 0.17.1 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown |
| `heck` | 0.4.1 | MIT OR Apache-2.0 | https://github.com/withoutboats/heck |
| `heck` | 0.5.0 | MIT OR Apache-2.0 | https://github.com/withoutboats/heck |
| `hermit-abi` | 0.5.2 | MIT OR Apache-2.0 | https://github.com/hermit-os/hermit-rs |
| `hex` | 0.4.3 | MIT OR Apache-2.0 | https://github.com/KokaKiwi/rust-hex |
| `html5ever` | 0.38.0 | MIT OR Apache-2.0 | https://github.com/servo/html5ever |
| `http` | 1.4.2 | MIT OR Apache-2.0 | https://github.com/hyperium/http |
| `http-body` | 1.0.1 | MIT | https://github.com/hyperium/http-body |
| `http-body-util` | 0.1.3 | MIT | https://github.com/hyperium/http-body |
| `httparse` | 1.10.1 | MIT OR Apache-2.0 | https://github.com/seanmonstar/httparse |
| `hyper` | 1.10.1 | MIT | https://github.com/hyperium/hyper |
| `hyper-util` | 0.1.20 | MIT | https://github.com/hyperium/hyper-util |
| `iana-time-zone` | 0.1.65 | MIT OR Apache-2.0 | https://github.com/strawlab/iana-time-zone |
| `iana-time-zone-haiku` | 0.1.2 | MIT OR Apache-2.0 | https://github.com/strawlab/iana-time-zone |
| `ico` | 0.5.0 | MIT | https://github.com/mdsteele/rust-ico |
| `icu_collections` | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_locale_core` | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_normalizer` | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_normalizer_data` | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_properties` | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_properties_data` | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_provider` | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `ident_case` | 1.0.1 | MIT/Apache-2.0 | https://github.com/TedDriggs/ident_case |
| `idna` | 1.1.0 | MIT OR Apache-2.0 | https://github.com/servo/rust-url/ |
| `idna_adapter` | 1.2.2 | Apache-2.0 OR MIT | https://github.com/hsivonen/idna_adapter |
| `indexmap` | 1.9.3 | Apache-2.0 OR MIT | https://github.com/bluss/indexmap |
| `indexmap` | 2.14.0 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/indexmap |
| `infer` | 0.19.0 | MIT | https://github.com/bojand/infer |
| `integer-encoding` | 3.0.4 | MIT | https://github.com/dermesser/integer-encoding-rs |
| `ipnet` | 2.12.0 | MIT OR Apache-2.0 | https://github.com/krisprice/ipnet |
| `is-docker` | 0.2.0 | MIT | https://github.com/TheLarkInn/is-docker |
| `is-wsl` | 0.4.0 | MIT | https://github.com/TheLarkInn/is-wsl |
| `itoa` | 1.0.18 | MIT OR Apache-2.0 | https://github.com/dtolnay/itoa |
| `javascriptcore-rs` | 1.1.2 | MIT | https://github.com/tauri-apps/javascriptcore-rs |
| `javascriptcore-rs-sys` | 1.1.1 | MIT | https://github.com/tauri-apps/javascriptcore-rs |
| `jni` | 0.21.1 | MIT/Apache-2.0 | https://github.com/jni-rs/jni-rs |
| `jni-sys` | 0.3.1 | MIT OR Apache-2.0 | https://github.com/jni-rs/jni-sys |
| `jni-sys` | 0.4.1 | MIT OR Apache-2.0 | https://github.com/jni-rs/jni-sys |
| `jni-sys-macros` | 0.4.1 | MIT OR Apache-2.0 | https://github.com/jni-rs/jni-sys |
| `jobserver` | 0.1.36 | MIT OR Apache-2.0 | https://github.com/rust-lang/jobserver-rs |
| `js-sys` | 0.3.102 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys |
| `json-patch` | 3.0.1 | MIT/Apache-2.0 | https://github.com/idubrov/json-patch |
| `jsonptr` | 0.6.3 | MIT OR Apache-2.0 | https://github.com/chanced/jsonptr |
| `keyboard-types` | 0.7.0 | MIT OR Apache-2.0 | https://github.com/pyfisch/keyboard-types |
| `lexical-core` | 1.0.6 | MIT/Apache-2.0 | https://github.com/Alexhuszagh/rust-lexical |
| `lexical-parse-float` | 1.0.6 | MIT/Apache-2.0 | https://github.com/Alexhuszagh/rust-lexical |
| `lexical-parse-integer` | 1.0.6 | MIT/Apache-2.0 | https://github.com/Alexhuszagh/rust-lexical |
| `lexical-util` | 1.0.7 | MIT/Apache-2.0 | https://github.com/Alexhuszagh/rust-lexical |
| `lexical-write-float` | 1.0.6 | MIT/Apache-2.0 | https://github.com/Alexhuszagh/rust-lexical |
| `lexical-write-integer` | 1.0.6 | MIT/Apache-2.0 | https://github.com/Alexhuszagh/rust-lexical |
| `libappindicator` | 0.9.0 | Apache-2.0 OR MIT |  |
| `libappindicator-sys` | 0.9.0 | Apache-2.0 OR MIT |  |
| `libc` | 0.2.186 | MIT OR Apache-2.0 | https://github.com/rust-lang/libc |
| `libdbus-sys` | 0.2.7 | Apache-2.0/MIT | https://github.com/diwic/dbus-rs |
| `libloading` | 0.7.4 | ISC | https://github.com/nagisa/rust_libloading/ |
| `libm` | 0.2.16 | MIT | https://github.com/rust-lang/compiler-builtins |
| `libredox` | 0.1.17 | MIT | https://gitlab.redox-os.org/redox-os/libredox.git |
| `linux-raw-sys` | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/sunfishcode/linux-raw-sys |
| `litemap` | 0.8.2 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `lock_api` | 0.4.14 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot |
| `log` | 0.4.33 | MIT OR Apache-2.0 | https://github.com/rust-lang/log |
| `lz4_flex` | 0.11.7 | MIT | https://github.com/pseitz/lz4_flex |
| `markup5ever` | 0.38.0 | MIT OR Apache-2.0 | https://github.com/servo/html5ever |
| `memchr` | 2.8.2 | Unlicense OR MIT | https://github.com/BurntSushi/memchr |
| `memoffset` | 0.9.1 | MIT | https://github.com/Gilnaa/memoffset |
| `mime` | 0.3.17 | MIT OR Apache-2.0 | https://github.com/hyperium/mime |
| `miniz_oxide` | 0.8.9 | MIT OR Zlib OR Apache-2.0 | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| `mio` | 1.2.1 | MIT | https://github.com/tokio-rs/mio |
| `muda` | 0.19.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/muda |
| `ndk` | 0.9.0 | MIT OR Apache-2.0 | https://github.com/rust-mobile/ndk |
| `ndk-sys` | 0.6.0+11769913 | MIT OR Apache-2.0 | https://github.com/rust-mobile/ndk |
| `new_debug_unreachable` | 1.0.6 | MIT | https://github.com/mbrubeck/rust-debug-unreachable |
| `nix` | 0.32.0 | MIT | https://github.com/nix-rust/nix |
| `num` | 0.4.3 | MIT OR Apache-2.0 | https://github.com/rust-num/num |
| `num_enum` | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | https://github.com/illicitonion/num_enum |
| `num_enum_derive` | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | https://github.com/illicitonion/num_enum |
| `num-bigint` | 0.4.8 | MIT OR Apache-2.0 | https://github.com/rust-num/num-bigint |
| `num-complex` | 0.4.6 | MIT OR Apache-2.0 | https://github.com/rust-num/num-complex |
| `num-conv` | 0.2.2 | MIT OR Apache-2.0 | https://github.com/jhpratt/num-conv |
| `num-integer` | 0.1.47 | MIT OR Apache-2.0 | https://github.com/rust-num/num-integer |
| `num-iter` | 0.1.46 | MIT OR Apache-2.0 | https://github.com/rust-num/num-iter |
| `num-rational` | 0.4.2 | MIT OR Apache-2.0 | https://github.com/rust-num/num-rational |
| `num-traits` | 0.2.19 | MIT OR Apache-2.0 | https://github.com/rust-num/num-traits |
| `objc2` | 0.6.4 | MIT | https://github.com/madsmtm/objc2 |
| `objc2-app-kit` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-cloud-kit` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-core-data` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-core-foundation` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-core-graphics` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-core-image` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-core-location` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-core-text` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-encode` | 4.1.0 | MIT | https://github.com/madsmtm/objc2 |
| `objc2-exception-helper` | 0.1.1 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-foundation` | 0.3.2 | MIT | https://github.com/madsmtm/objc2 |
| `objc2-io-surface` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-quartz-core` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-ui-kit` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-user-notifications` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `objc2-web-kit` | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| `once_cell` | 1.21.4 | MIT OR Apache-2.0 | https://github.com/matklad/once_cell |
| `open` | 5.3.6 | MIT | https://github.com/Byron/open-rs |
| `option-ext` | 0.2.0 | MPL-2.0 | https://github.com/soc/option-ext.git |
| `ordered-float` | 2.10.1 | MIT | https://github.com/reem/rust-ordered-float |
| `ordered-stream` | 0.2.0 | MIT OR Apache-2.0 | https://github.com/danieldg/ordered-stream |
| `pango` | 0.18.3 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `pango-sys` | 0.18.0 | MIT | https://github.com/gtk-rs/gtk-rs-core |
| `parking` | 2.2.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/parking |
| `parking_lot` | 0.12.5 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot |
| `parking_lot_core` | 0.9.12 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot |
| `parquet` | 54.3.1 | Apache-2.0 | https://github.com/apache/arrow-rs |
| `parquet-reader` | 0.1.0 | MIT |  |
| `paste` | 1.0.15 | MIT OR Apache-2.0 | https://github.com/dtolnay/paste |
| `percent-encoding` | 2.3.2 | MIT OR Apache-2.0 | https://github.com/servo/rust-url/ |
| `phf` | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf |
| `phf_codegen` | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf |
| `phf_generator` | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf |
| `phf_macros` | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf |
| `phf_shared` | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf |
| `pin-project-lite` | 0.2.17 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project-lite |
| `piper` | 0.2.5 | MIT OR Apache-2.0 | https://github.com/smol-rs/piper |
| `pkg-config` | 0.3.33 | MIT OR Apache-2.0 | https://github.com/rust-lang/pkg-config-rs |
| `plist` | 1.9.0 | MIT | https://github.com/ebarnard/rust-plist/ |
| `png` | 0.17.16 | MIT OR Apache-2.0 | https://github.com/image-rs/image-png |
| `png` | 0.18.1 | MIT OR Apache-2.0 | https://github.com/image-rs/image-png |
| `polling` | 3.11.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/polling |
| `potential_utf` | 0.1.5 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `powerfmt` | 0.2.0 | MIT OR Apache-2.0 | https://github.com/jhpratt/powerfmt |
| `precomputed-hash` | 0.1.1 | MIT | https://github.com/emilio/precomputed-hash |
| `proc-macro-crate` | 1.3.1 | MIT OR Apache-2.0 | https://github.com/bkchr/proc-macro-crate |
| `proc-macro-crate` | 2.0.2 | MIT OR Apache-2.0 | https://github.com/bkchr/proc-macro-crate |
| `proc-macro-crate` | 3.5.0 | MIT OR Apache-2.0 | https://github.com/bkchr/proc-macro-crate |
| `proc-macro-error` | 1.0.4 | MIT OR Apache-2.0 | https://gitlab.com/CreepySkeleton/proc-macro-error |
| `proc-macro-error-attr` | 1.0.4 | MIT OR Apache-2.0 | https://gitlab.com/CreepySkeleton/proc-macro-error |
| `proc-macro2` | 1.0.106 | MIT OR Apache-2.0 | https://github.com/dtolnay/proc-macro2 |
| `quick-xml` | 0.39.4 | MIT | https://github.com/tafia/quick-xml |
| `quote` | 1.0.46 | MIT OR Apache-2.0 | https://github.com/dtolnay/quote |
| `r-efi` | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| `r-efi` | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| `raw-window-handle` | 0.6.2 | MIT OR Apache-2.0 OR Zlib | https://github.com/rust-windowing/raw-window-handle |
| `redox_syscall` | 0.5.18 | MIT | https://gitlab.redox-os.org/redox-os/syscall |
| `redox_users` | 0.5.2 | MIT | https://gitlab.redox-os.org/redox-os/users |
| `ref-cast` | 1.0.25 | MIT OR Apache-2.0 | https://github.com/dtolnay/ref-cast |
| `ref-cast-impl` | 1.0.25 | MIT OR Apache-2.0 | https://github.com/dtolnay/ref-cast |
| `regex` | 1.12.4 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex |
| `regex-automata` | 0.4.14 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex |
| `regex-syntax` | 0.8.11 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex |
| `reqwest` | 0.13.4 | MIT OR Apache-2.0 | https://github.com/seanmonstar/reqwest |
| `rfd` | 0.16.0 | MIT | https://github.com/PolyMeilex/rfd |
| `rust_xlsxwriter` | 0.107.0 | MIT OR Apache-2.0 | https://github.com/jmcnamara/rust_xlsxwriter |
| `rustc_version` | 0.4.1 | MIT OR Apache-2.0 | https://github.com/djc/rustc-version-rs |
| `rustc-hash` | 2.1.2 | Apache-2.0 OR MIT | https://github.com/rust-lang/rustc-hash |
| `rustix` | 1.1.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/rustix |
| `rustversion` | 1.0.22 | MIT OR Apache-2.0 | https://github.com/dtolnay/rustversion |
| `ryu` | 1.0.23 | Apache-2.0 OR BSL-1.0 | https://github.com/dtolnay/ryu |
| `same-file` | 1.0.6 | Unlicense/MIT | https://github.com/BurntSushi/same-file |
| `schemars` | 0.8.22 | MIT | https://github.com/GREsau/schemars |
| `schemars` | 0.9.0 | MIT | https://github.com/GREsau/schemars |
| `schemars` | 1.2.1 | MIT | https://github.com/GREsau/schemars |
| `schemars_derive` | 0.8.22 | MIT | https://github.com/GREsau/schemars |
| `scopeguard` | 1.2.0 | MIT OR Apache-2.0 | https://github.com/bluss/scopeguard |
| `selectors` | 0.36.1 | MPL-2.0 | https://github.com/servo/stylo |
| `semver` | 1.0.28 | MIT OR Apache-2.0 | https://github.com/dtolnay/semver |
| `seq-macro` | 0.3.6 | MIT OR Apache-2.0 | https://github.com/dtolnay/seq-macro |
| `serde` | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `serde_core` | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `serde_derive` | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `serde_derive_internals` | 0.29.1 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `serde_json` | 1.0.150 | MIT OR Apache-2.0 | https://github.com/serde-rs/json |
| `serde_repr` | 0.1.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/serde-repr |
| `serde_spanned` | 0.6.9 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `serde_spanned` | 1.1.1 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `serde_with` | 3.21.0 | MIT OR Apache-2.0 | https://github.com/jonasbb/serde_with/ |
| `serde_with_macros` | 3.21.0 | MIT OR Apache-2.0 | https://github.com/jonasbb/serde_with/ |
| `serde-untagged` | 0.1.9 | MIT OR Apache-2.0 | https://github.com/dtolnay/serde-untagged |
| `serialize-to-javascript` | 0.1.2 | MIT OR Apache-2.0 | https://github.com/chippers/serialize-to-javascript |
| `serialize-to-javascript-impl` | 0.1.2 | MIT OR Apache-2.0 | https://github.com/chippers/serialize-to-javascript |
| `servo_arc` | 0.4.3 | MIT OR Apache-2.0 | https://github.com/servo/stylo |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes |
| `shlex` | 2.0.1 | MIT OR Apache-2.0 | https://github.com/comex/rust-shlex |
| `signal-hook-registry` | 1.4.8 | MIT OR Apache-2.0 | https://github.com/vorner/signal-hook |
| `simd-adler32` | 0.3.9 | MIT | https://github.com/mcountryman/simd-adler32 |
| `siphasher` | 1.0.3 | MIT/Apache-2.0 | https://github.com/jedisct1/rust-siphash |
| `slab` | 0.4.12 | MIT | https://github.com/tokio-rs/slab |
| `smallvec` | 1.15.2 | MIT OR Apache-2.0 | https://github.com/servo/rust-smallvec |
| `snap` | 1.1.2 | BSD-3-Clause | https://github.com/BurntSushi/rust-snappy |
| `socket2` | 0.6.4 | MIT OR Apache-2.0 | https://github.com/rust-lang/socket2 |
| `softbuffer` | 0.4.8 | MIT OR Apache-2.0 | https://github.com/rust-windowing/softbuffer |
| `soup3` | 0.5.0 | MIT | https://gitlab.gnome.org/World/Rust/soup3-rs |
| `soup3-sys` | 0.5.0 | MIT | https://gitlab.gnome.org/World/Rust/soup3-rs |
| `stable_deref_trait` | 1.2.1 | MIT OR Apache-2.0 | https://github.com/storyyeller/stable_deref_trait |
| `static_assertions` | 1.1.0 | MIT OR Apache-2.0 | https://github.com/nvzqz/static-assertions-rs |
| `string_cache` | 0.9.0 | MIT OR Apache-2.0 | https://github.com/servo/string-cache |
| `string_cache_codegen` | 0.6.1 | MIT OR Apache-2.0 | https://github.com/servo/string-cache |
| `strsim` | 0.11.1 | MIT | https://github.com/rapidfuzz/strsim-rs |
| `swift-rs` | 1.0.7 | MIT OR Apache-2.0 | https://github.com/Brendonovich/swift-rs |
| `syn` | 1.0.109 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `syn` | 2.0.118 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `syn` | 3.0.3 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `sync_wrapper` | 1.0.2 | Apache-2.0 | https://github.com/Actyx/sync_wrapper |
| `synstructure` | 0.13.2 | MIT | https://github.com/mystor/synstructure |
| `system-deps` | 6.2.2 | MIT OR Apache-2.0 | https://github.com/gdesmott/system-deps |
| `tao` | 0.35.3 | Apache-2.0 | https://github.com/tauri-apps/tao |
| `tao-macros` | 0.1.3 | MIT OR Apache-2.0 | https://github.com/tauri-apps/tao |
| `target-lexicon` | 0.12.16 | Apache-2.0 WITH LLVM-exception | https://github.com/bytecodealliance/target-lexicon |
| `tauri` | 2.11.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| `tauri-build` | 2.6.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| `tauri-codegen` | 2.6.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| `tauri-macros` | 2.6.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| `tauri-plugin` | 2.6.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| `tauri-plugin-dialog` | 2.7.1 | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace |
| `tauri-plugin-fs` | 2.5.1 | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace |
| `tauri-plugin-opener` | 2.5.4 | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace |
| `tauri-plugin-single-instance` | 2.4.2 | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace |
| `tauri-plugin-store` | 2.4.4 | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace |
| `tauri-plugin-window-state` | 2.4.1 | Apache-2.0 OR MIT | https://github.com/tauri-apps/plugins-workspace |
| `tauri-runtime` | 2.11.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| `tauri-runtime-wry` | 2.11.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| `tauri-utils` | 2.9.3 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri |
| `tauri-winres` | 0.3.6 | MIT | https://github.com/tauri-apps/winres |
| `tempfile` | 3.27.0 | MIT OR Apache-2.0 | https://github.com/Stebalien/tempfile |
| `tendril` | 0.5.0 | MIT OR Apache-2.0 | https://github.com/servo/html5ever |
| `thiserror` | 1.0.69 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `thiserror` | 2.0.18 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `thiserror-impl` | 1.0.69 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `thiserror-impl` | 2.0.18 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `thrift` | 0.17.0 | Apache-2.0 | https://github.com/apache/thrift/tree/master/lib/rs |
| `time` | 0.3.51 | MIT OR Apache-2.0 | https://github.com/time-rs/time |
| `time-core` | 0.1.9 | MIT OR Apache-2.0 | https://github.com/time-rs/time |
| `time-macros` | 0.2.30 | MIT OR Apache-2.0 | https://github.com/time-rs/time |
| `tiny-keccak` | 2.0.2 | CC0-1.0 | https://github.com/debris/tiny-keccak |
| `tinystr` | 0.8.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `tinyvec` | 1.11.0 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/tinyvec |
| `tinyvec_macros` | 0.1.1 | MIT OR Apache-2.0 OR Zlib | https://github.com/Soveu/tinyvec_macros |
| `tokio` | 1.52.3 | MIT | https://github.com/tokio-rs/tokio |
| `tokio-macros` | 2.7.2 | MIT | https://github.com/tokio-rs/tokio |
| `tokio-util` | 0.7.18 | MIT | https://github.com/tokio-rs/tokio |
| `toml` | 0.8.2 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml` | 0.9.12+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml` | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_datetime` | 0.6.3 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_datetime` | 0.7.5+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_datetime` | 1.1.1+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_edit` | 0.19.15 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_edit` | 0.20.2 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_edit` | 0.25.12+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_parser` | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_writer` | 1.1.1+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `tower` | 0.5.3 | MIT | https://github.com/tower-rs/tower |
| `tower-http` | 0.6.11 | MIT | https://github.com/tower-rs/tower-http |
| `tower-layer` | 0.3.3 | MIT | https://github.com/tower-rs/tower |
| `tower-service` | 0.3.3 | MIT | https://github.com/tower-rs/tower |
| `tracing` | 0.1.44 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-attributes` | 0.1.31 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-core` | 0.1.36 | MIT | https://github.com/tokio-rs/tracing |
| `tray-icon` | 0.24.1 | MIT OR Apache-2.0 | https://github.com/tauri-apps/tray-icon |
| `try-lock` | 0.2.5 | MIT | https://github.com/seanmonstar/try-lock |
| `twox-hash` | 1.6.3 | MIT | https://github.com/shepmaster/twox-hash |
| `twox-hash` | 2.1.5 | MIT | https://github.com/shepmaster/twox-hash |
| `typed-path` | 0.13.0 | MIT OR Apache-2.0 | https://github.com/chipsenkbeil/typed-path |
| `typeid` | 1.0.3 | MIT OR Apache-2.0 | https://github.com/dtolnay/typeid |
| `typenum` | 1.20.1 | MIT OR Apache-2.0 | https://github.com/paholg/typenum |
| `uds_windows` | 1.2.1 | MIT | https://github.com/haraldh/rust_uds_windows |
| `unic-char-property` | 0.9.0 | MIT/Apache-2.0 | https://github.com/open-i18n/rust-unic/ |
| `unic-char-range` | 0.9.0 | MIT/Apache-2.0 | https://github.com/open-i18n/rust-unic/ |
| `unic-common` | 0.9.0 | MIT/Apache-2.0 | https://github.com/open-i18n/rust-unic/ |
| `unic-ucd-ident` | 0.9.0 | MIT/Apache-2.0 | https://github.com/open-i18n/rust-unic/ |
| `unic-ucd-version` | 0.9.0 | MIT/Apache-2.0 | https://github.com/open-i18n/rust-unic/ |
| `unicode-ident` | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | https://github.com/dtolnay/unicode-ident |
| `unicode-segmentation` | 1.13.3 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-segmentation |
| `url` | 2.5.8 | MIT OR Apache-2.0 | https://github.com/servo/rust-url |
| `urlpattern` | 0.3.0 | MIT | https://github.com/denoland/rust-urlpattern |
| `utf-8` | 0.7.6 | MIT OR Apache-2.0 | https://github.com/SimonSapin/rust-utf8 |
| `utf8_iter` | 1.0.4 | Apache-2.0 OR MIT | https://github.com/hsivonen/utf8_iter |
| `uuid` | 1.23.3 | Apache-2.0 OR MIT | https://github.com/uuid-rs/uuid |
| `version_check` | 0.9.5 | MIT/Apache-2.0 | https://github.com/SergioBenitez/version_check |
| `version-compare` | 0.2.1 | MIT | https://gitlab.com/timvisee/version-compare |
| `vswhom` | 0.1.0 | MIT | https://github.com/nabijaczleweli/vswhom.rs |
| `vswhom-sys` | 0.1.3 | MIT | https://github.com/nabijaczleweli/vswhom-sys.rs |
| `walkdir` | 2.5.0 | Unlicense/MIT | https://github.com/BurntSushi/walkdir |
| `want` | 0.3.1 | MIT | https://github.com/seanmonstar/want |
| `wasi` | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wasi |
| `wasip2` | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wasi-rs |
| `wasm-bindgen` | 0.2.125 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen |
| `wasm-bindgen-futures` | 0.4.75 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures |
| `wasm-bindgen-macro` | 0.2.125 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro |
| `wasm-bindgen-macro-support` | 0.2.125 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro-support |
| `wasm-bindgen-shared` | 0.2.125 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared |
| `wasm-streams` | 0.5.0 | MIT OR Apache-2.0 | https://github.com/MattiasBuelens/wasm-streams/ |
| `web_atoms` | 0.2.5 | MIT OR Apache-2.0 | https://github.com/servo/html5ever |
| `web-sys` | 0.3.102 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys |
| `webkit2gtk` | 2.0.2 | MIT | https://github.com/tauri-apps/webkit2gtk-rs |
| `webkit2gtk-sys` | 2.0.2 | MIT | https://github.com/tauri-apps/webkit2gtk-rs |
| `webview2-com` | 0.38.2 | MIT | https://github.com/wravery/webview2-rs |
| `webview2-com-macros` | 0.8.1 | MIT | https://github.com/wravery/webview2-rs |
| `webview2-com-sys` | 0.38.2 | MIT | https://github.com/wravery/webview2-rs |
| `winapi` | 0.3.9 | MIT/Apache-2.0 | https://github.com/retep998/winapi-rs |
| `winapi-i686-pc-windows-gnu` | 0.4.0 | MIT/Apache-2.0 | https://github.com/retep998/winapi-rs |
| `winapi-util` | 0.1.11 | Unlicense OR MIT | https://github.com/BurntSushi/winapi-util |
| `winapi-x86_64-pc-windows-gnu` | 0.4.0 | MIT/Apache-2.0 | https://github.com/retep998/winapi-rs |
| `window-vibrancy` | 0.6.0 | Apache-2.0 OR MIT | https://github.com/tauri-apps/tauri-plugin-vibrancy |
| `windows` | 0.61.3 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_aarch64_gnullvm` | 0.42.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_aarch64_gnullvm` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_aarch64_gnullvm` | 0.53.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_aarch64_msvc` | 0.42.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_aarch64_msvc` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_aarch64_msvc` | 0.53.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_gnu` | 0.42.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_gnu` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_gnu` | 0.53.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_gnullvm` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_gnullvm` | 0.53.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_msvc` | 0.42.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_msvc` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_msvc` | 0.53.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_gnu` | 0.42.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_gnu` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_gnu` | 0.53.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_gnullvm` | 0.42.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_gnullvm` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_gnullvm` | 0.53.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_msvc` | 0.42.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_msvc` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_msvc` | 0.53.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-collections` | 0.2.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-core` | 0.61.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-core` | 0.62.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-future` | 0.2.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-implement` | 0.60.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-interface` | 0.59.3 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-link` | 0.1.3 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-link` | 0.2.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-numerics` | 0.2.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-result` | 0.3.4 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-result` | 0.4.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-strings` | 0.4.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-strings` | 0.5.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-sys` | 0.45.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-sys` | 0.59.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-sys` | 0.60.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-sys` | 0.61.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-targets` | 0.42.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-targets` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-targets` | 0.53.5 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-threading` | 0.1.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-version` | 0.1.7 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `winnow` | 0.5.40 | MIT | https://github.com/winnow-rs/winnow |
| `winnow` | 0.7.15 | MIT | https://github.com/winnow-rs/winnow |
| `winnow` | 1.0.3 | MIT | https://github.com/winnow-rs/winnow |
| `winreg` | 0.55.0 | MIT | https://github.com/gentoo90/winreg-rs |
| `wit-bindgen` | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wit-bindgen |
| `writeable` | 0.6.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `wry` | 0.55.1 | Apache-2.0 OR MIT | https://github.com/tauri-apps/wry |
| `x11` | 2.21.0 | MIT | https://github.com/AltF02/x11-rs.git |
| `x11-dl` | 2.21.0 | MIT | https://github.com/AltF02/x11-rs.git |
| `yoke` | 0.8.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `yoke-derive` | 0.8.2 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zbus` | 5.16.0 | MIT | https://github.com/z-galaxy/zbus/ |
| `zbus_macros` | 5.16.0 | MIT | https://github.com/z-galaxy/zbus/ |
| `zbus_names` | 4.3.2 | MIT | https://github.com/z-galaxy/zbus/ |
| `zerocopy` | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy |
| `zerocopy-derive` | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy |
| `zerofrom` | 0.1.8 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zerofrom-derive` | 0.1.7 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zeroize` | 1.9.2 | Apache-2.0 OR MIT | https://github.com/RustCrypto/utils |
| `zeroize_derive` | 1.5.0 | Apache-2.0 OR MIT | https://github.com/RustCrypto/utils |
| `zerotrie` | 0.2.4 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zerovec` | 0.11.6 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zerovec-derive` | 0.11.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zip` | 9.10.1 | MIT | https://github.com/zip-rs/zip2 |
| `zlib-rs` | 0.6.10 | Zlib | https://github.com/trifectatechfoundation/zlib-rs |
| `zmij` | 1.0.21 | MIT | https://github.com/dtolnay/zmij |
| `zopfli` | 0.8.3 | Apache-2.0 | https://github.com/zopfli-rs/zopfli |
| `zstd` | 0.13.6 | BSD-3-Clause | https://github.com/gyscos/zstd-rs |
| `zstd-safe` | 7.4.2 | BSD-3-Clause | https://github.com/gyscos/zstd-rs |
| `zstd-sys` | 2.2.1+zstd.1.6.0 | BSD-3-Clause AND BSD-2-Clause | https://github.com/gyscos/zstd-rs |
| `zvariant` | 5.12.0 | MIT | https://github.com/z-galaxy/zbus/ |
| `zvariant_derive` | 5.12.0 | MIT | https://github.com/z-galaxy/zbus/ |
| `zvariant_utils` | 3.4.0 | MIT | https://github.com/z-galaxy/zbus/ |

## Preview release status

The Windows preview installer is unsigned. This notice does not make the installer code-signed or imply that any upstream project endorses this build.
