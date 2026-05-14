# {{name}}

A Cleon Protocol skill scaffolded with `cleon-skill init`.

## Layout

```
{{name}}/
├── manifest.json   # Skill manifest (cleon/skill/v1)
├── handler.rs      # Skill implementation (stub)
├── Cargo.toml      # Cargo manifest for the handler crate
└── README.md       # You are here
```

## Workflow

1. Edit `manifest.json` — update `interface.input`/`interface.output` JSON
   Schemas, declare your `permissions.scopes`, set the
   `execution.endpoint_pattern` to your deployment URL.
2. Implement `invoke()` in `handler.rs` (or replace this scaffold with your
   language/framework of choice — the protocol is implementation-agnostic).
3. Validate the manifest:

   ```sh
   cleon-skill validate
   ```

4. Compute the canonical content hash (the value that will be registered
   on-chain):

   ```sh
   cleon-skill hash
   ```

5. Pin the manifest to IPFS and publish to the Skill Registry. (Publish flow
   is added in a forthcoming version of the kit.)

## License

Choose your own license. The skill itself is not bound to the kit's MIT license.
