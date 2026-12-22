# Vendor declarations

One TOML file per vendor. The file stem is the vendor name (the key returned by
`caiv::load_vendors`). Each file declares:

- `[[access]]` methods: how a tool reaches the vendor (harness, path letter, output
  format, argv template, brief delivery, meter floors). One source owns a launch:
  where the harness card (`caih`) declares the launches, as for `agy`, the access
  here names the card and declares no argv, brief delivery or timeout.
- `[[models]]`: the models the vendor serves (maker, context size, supported access
  methods, pricing, floors).

These files are data consumed by `caiv::load_vendors`. After the `cai-m` switch
(slice 04), `cai-m` reads them from the published `caiv` release.

## Dates and sources

Prices, limits, reset times and model lists age. A file, an access or a model says
when and where they were read: `as_of = "YYYY-MM-DD"` and `source` (an address or a
command). An entry without its own takes the file's. `caiv check` names what has
neither as a notice, not an error. Nothing is dated that was not read there.

## Unknown fields

`caiv check` owns these files and refuses every field it does not know. A library
that reads them passes over an added field with a notice naming the file, so that
adding one holds nobody up; a field about zones, prices or rights is refused there
too. Only a change to what an existing field means raises `schema` (a number at the
top of a file, 1 when absent), and an older reader refuses such a file.

## Notes

- `anthropic.toml` access `claude-notebook-ssh` carries a placeholder host name
  (`notebook-host`) in its argv. The host name is operator-supplied at run time and is
  never journaled; the access note in that file states this. The declaration is copied
  as-is from the reference source.
- A brief is never placed in argv. `{brief}` is forbidden; only `{brief_file}` and
  `{model}` (plus `{workdir}` and `{timeout_s}`) are accepted by
  `caiv::validate_argv_template`.
