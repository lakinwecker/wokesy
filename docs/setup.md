# Setup

## Settings

Every setting is an environment variable. The secrets, with what each is for, are in [`secretspec.toml`](../secretspec.toml). The rest, with their defaults, are fields of the `Config` structs, starting at [`src/app/config.rs`](../src/app/config.rs). The field `wake.page_cooldown` is the variable `WOKESY_WAKE__PAGE_COOLDOWN`.

Set them with [`secretspec set`](development.md#run-it-against-real-zulip-and-pagerduty) on your machine, and in [the Secret](deploy.md#change-a-setting) in Kubernetes.

## PagerDuty

1. Create a REST API key that can write, under **Integrations → API Access Keys**. It is `WOKESY_PAGERDUTY__TOKEN`.
2. Create a schedule with nobody on it, such as `overrides`. Its id is `WOKESY_WAKE__SCHEDULES`.
3. Give the escalation policy three levels:
   1. the empty schedule;
   2. the regular schedule;
   3. a 24/7 backup schedule.
4. Put the policy's id in `WOKESY_ON_CALL__ESCALATION_POLICIES`.
5. For `page`, add an **Events API V2** integration to the service that pages should alert. Its integration key is `WOKESY_PAGERDUTY__EVENTS__ROUTING_KEY`.
6. For an account in the EU region, also set:

   ```sh
   WOKESY_PAGERDUTY__BASE_URL=https://api.eu.pagerduty.com/
   WOKESY_PAGERDUTY__EVENTS__URL=https://events.eu.pagerduty.com/
   ```

PagerDuty skips level 1 while it is empty, so alerts reach the regular schedule as before. After `wake me`, the sender is alone at level 1, and level 2 hears only if the sender doesn't acknowledge within level 1's escalation timeout. Set that timeout to how long you give them.

Never name the regular schedule in `WOKESY_WAKE__SCHEDULES`. On a shift-based schedule, which is every schedule PagerDuty creates today, `wake me` adds the sender alongside the people already on it, and a page alerts all of them at once.

## Zulip

1. Create a **Generic bot**. Set `WOKESY_ZULIP__SITE` to the organization's URL, and `WOKESY_ZULIP__EMAIL` and `WOKESY_ZULIP__API_KEY` to the bot's.
2. Choose the channels: `WOKESY_ANNOUNCEMENTS__CHANNEL` for who is on call and every page, `WOKESY_WAKE__CHANNELS` for commands, and `WOKESY_STATUS__CHANNEL` for the bot's own start, health, and shutdown posts. Names must match Zulip exactly, case included.
3. Subscribe the bot to each of those channels that is private.

### Link someone wokesy didn't match

Wokesy shows an unmatched person by their plain PagerDuty name instead of a mention, and refuses their `wake me`.

1. Find their email address in PagerDuty, and their user ID in their Zulip profile.
2. Add `<email>=<zulip user id>` to `WOKESY_PEOPLE__LINKS`, comma-separated.
3. [Apply the change](deploy.md#change-a-setting).
