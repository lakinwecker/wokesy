# Development

Install [Nix](https://nixos.org/download/) and [devenv](https://devenv.sh/) 2.4 or later. Read [AGENTS.md](../AGENTS.md) before you change the code.

```sh
devenv shell
bacon           # cargo check on every save; c for clippy, t for tests
devenv test     # fmt, clippy, tests, doc tests, and test-manifests, as CI runs them
```

The tests need no PagerDuty or Zulip account.

## Run it against real Zulip and PagerDuty

`page` alerts real people, and `wake me` changes real schedules.

```sh
run-on-zulip            # asks for the required secrets on the first run
secretspec set <NAME>   # sets an optional one, such as WOKESY_WAKE__SCHEDULES
```

## Build the image

```sh
nix build .#container
docker load < result
```

## Update nixpkgs and Rust

`flake.lock` and `devenv.lock` must pin the same nixpkgs and rust-overlay:

```sh
nix flake update nixpkgs rust-overlay
devenv update nixpkgs rust-overlay
```
