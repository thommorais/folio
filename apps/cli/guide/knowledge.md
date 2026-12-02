# folio knowledge base

`folio kb` holds notes that outlive a project: a fix, a snippet, a tool quirk.
It needs no project, and every signed-in user reads and writes all of it. Run
`folio search "<error text>"` before you debug an error, and write the note while
the fix is fresh.

```bash
folio kb add "Realtime hangs behind Railway" --tags pocketbase,railway \
  --symptom "subscriptions never connect" \
  --error "net::ERR_INCOMPLETE_CHUNKED_ENCODING" --error "EventSource failed" \
  --cause "the proxy buffers the SSE response" \
  --fix "disable response buffering" \
  --verify "curl -N streams events" --source https://docs.example.dev/sse
```

- Every field flag is optional, and `--body -` takes the rest. A snippet is a
  note with no fields.
- Pass `--error` once per message, verbatim: search matches the words. A comma
  inside an `--error` stays part of the text.
- On `kb update` a passed field replaces its value and `--fix ""` clears it.
  `--error` replaces the whole set and `--error ""` clears it.
