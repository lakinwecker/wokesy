# Wokesy

Wokesy is a Zulip bot for a team on call in PagerDuty. It posts who is on call in a Zulip topic, and posts again when that changes. People mention it to page whoever is on call, or to take the alerts themselves for a while.

## Commands

Start a message with `@**Wokesy**` in one of wokesy's channels. Anywhere else, wokesy replies with the channels it uses.

```
@**Wokesy** wake me for 4h
```

- `page example.com is down`: PagerDuty alerts whoever is on call. Anyone can page.
- `wake me for 4h`: PagerDuty alerts you first for 4 hours, and the regular rota only if you don't acknowledge. `90m`, `1h30m`, `2 days`, and `an hour` work too.
- `stop waking me`: ends your `wake me` early.
- `back to defaults`: ends every `wake me`, everyone's.
- `who is on call`: who is on call now, level by level.
- `help`: the list of commands.

A check mark on your message means the change went through. "On call changed" in the on-call topic shows the result.

Any message to wokesy with the word `default` in it runs `back to defaults`, unless it starts with another command.

## Running it

- [Setup](docs/setup.md): PagerDuty, Zulip, and the settings.
- [Deploy](docs/deploy.md): install, release, roll back, change a setting.
- [Troubleshooting](docs/troubleshooting.md)
- [Development](docs/development.md)

## License

GNU Affero General Public License, version 3. See [LICENSE](LICENSE).
