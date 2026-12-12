# Tooling

## Packages

- `arrow init <name>` scaffolds `arrow.toml` plus `src/main.arw`.
- `arrow add <pkg> --path <dir>` registers a dependency.
- `arrow install` fetches dependencies.
- `arrow publish --registry <dir>` writes `arrow.lock` and `arrow.sbom.json`
  with SHA-256 provenance.
- `arrow audit` and `arrow search <query>` inspect the graph and registry.
- `arrow dist` bundles a release artifact.

Only local path dependencies are supported; there is no public registry yet.

## Editor and formatter

- `arrow lsp` runs a JSON-RPC language server on stdio.
- `arrow fmt <file>` formats ArrowLang source in place.
- `arrow new <name> --template <t>` scaffolds from a template
  (`ai`, `chip`, `sim`, `math`, or the default vector example).

## Testing and debugging

- `arrow test <file>` runs the file and reports its exit status.
- `arrow repl` evaluates statements from stdin.
- `arrow doc <file>` prints documentation for declarations.
- `arrow debug <file> [--script <file>]` steps through the IR trace.
- `arrow fuzz --iterations N` differentially fuzzes the native and turbo
  backends and delta-minimizes mismatches.

## C interop

`@cImport("header.h")` notes a C header for the turbo backend. The C source
is emitted next to the build output; link the resulting object with your own
build as usual.
