[Русский](README.md) | English

# Tap for `dshr`

This directory is a template for the contents of a separate **tap** repository, without which
`brew install maximusmakarov/dshr/dshr` is impossible. The tap itself lives outside the main
repository (`maximusmakarov/homebrew-dshr`), because Homebrew determines a tap
by the repository name `homebrew-<tap>`.

## What's here

The formula is not stored by hand: the release run renders it
(`.github/workflows/release.yml`, step `render ghcr formula`) into
`dist/dshr-ghcr.rb`, and `scripts/sync-homebrew-tap.sh` puts it into the tap.

```
packaging/homebrew-tap/
└── README.md          # этот файл: раскладка tap и порядок действий
```

## One-time setup (owner)

Done: the `maximusmakarov/homebrew-dshr` repository was created and the `0.1.0` formula
was published. Below is what to repeat when recreating the tap.

1. Create a public repository `maximusmakarov/homebrew-dshr`.
2. Clone it next to the main repository:

   ```sh
   git clone git@github.com:maximusmakarov/homebrew-dshr.git ../homebrew-dshr
   ```

3. Make sure the package `ghcr.io/maximusmakarov/deepseek_harness_rust/dshr`
   is public: brew pulls the blob anonymously, while a private package gives a 404 on `brew install`.

## Publishing a version

```sh
# после релизного прогона на теге v0.1.0 (dist/dshr-ghcr.rb собран из артефактов)
scripts/sync-homebrew-tap.sh ../homebrew-dshr --formula dist/dshr-ghcr.rb --dry-run
scripts/sync-homebrew-tap.sh ../homebrew-dshr --formula dist/dshr-ghcr.rb --push
```

The script checks `root_url "https://ghcr.io/v2/..."`, the presence of bottle `sha256`,
`ruby -c`, copies the formula into `Formula/dshr.rb`, commits `dshr <version>` and
with `--push` pushes it to the tap. The version is read from the release URL (the
formula has no `version` line — `brew audit --strict` rejects it). Re-running with the same
formula does not create an empty commit.

The generated formula passes `brew audit --strict` without warnings
(verified on Homebrew 7.0.13): the `bottle do` block is sorted
(ARM macOS → Intel macOS → ARM Linux → Intel Linux) and the digests are aligned.

## User check

```sh
brew tap maximusmakarov/dshr
brew trust maximusmakarov/dshr          # Homebrew 7: иначе «untrusted tap»
brew install maximusmakarov/dshr/dshr
brew test dshr
dshr --version
```

`brew install` must actually **pour** the bottle, not build from
sources: otherwise `bottle do` did not match the platform or the index does not contain the
needed manifest (`brew install -v` shows manifest selection).

## Verified on 0.1.0 (16.11.2026)

`brew tap maximusmakarov/dshr` sees the formula, `brew audit --strict` — 0
warnings, `brew fetch maximusmakarov/dshr/dshr` downloaded the index manifest and
the `arm64_sequoia` bottle from GHCR anonymously, sha256 matched the formula and the
`v0.1.0` release asset (`1f086b6a…`), `brew install maximusmakarov/dshr/dshr` poured
the bottle (`poured_from_bottle: true`), `brew test dshr` and `dshr --version`
pass. The index contained all four platforms.

## Limitations

- If another tap has a formula with the same name, brew refuses to resolve
  the short name (`Formulae found in multiple taps`). Fixed by the full name
  `maximusmakarov/dshr/dshr` or `brew untap <extra-tap>`.

- The `ghcr.io/<owner>/<repo>/dshr:<version>` index is one per version and contains all
  built platforms (`sonoma`, `arm64_sequoia`, `x86_64_linux`,
  `aarch64_linux`); a missing platform is not a render error but the absence of the
  corresponding bottle in the release artifact.
- The formula is not signed separately from the bundle archive: trust in the bottle is
  trust in the GHCR package and its owner.
- Notarization does not apply to bottles (only to macOS `.app`).
