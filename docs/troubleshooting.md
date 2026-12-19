# Troubleshooting

```sh
kubectl -n wokesy logs deployment/wokesy
kubectl -n wokesy logs deployment/wokesy --previous   # the pod before the last restart
```

## The pod restarts in a loop

The first lines of the `--previous` log name the setting that is missing or misspelled. A variable such as `WOKESY_SERVICE_HOST` comes from a Service in the namespace: keep `enableServiceLinks: false`.

## The pod is never Ready

PagerDuty refuses the key or can't be reached. Check `WOKESY_PAGERDUTY__TOKEN`, and the [EU URLs](setup.md#pagerduty) on an EU account. The `wokesy status` topic says whether wokesy keeps trying or a person must fix it.

## No "On call now" after a start, or no reply to a mention

- The message must start with the mention.
- The bot must be a Generic bot, subscribed to every private channel it uses, and the channel names must match Zulip exactly.
- Search the log for `on-call announcement delivery failed` and `zulip request failed`. Each has Zulip's reason.

## Every post comes twice

Two copies of wokesy run. Scale back to one.

## A reply you didn't expect

- `I only take commands in the open`: the channel is not in `WOKESY_WAKE__CHANNELS`.
- `I'm still reading PagerDuty`, for minutes: the log has `keeping the previous roster` or `keeping the previous directory`, with the reason.
- `I don't know which PagerDuty user you are`: [link them](setup.md#link-someone-wokesy-didnt-match).
- `Waking is not set up here`: set `WOKESY_WAKE__SCHEDULES`.
- `Paging is not set up here`: set `WOKESY_PAGERDUTY__EVENTS__ROUTING_KEY`.
- `I couldn't page`: the reply has PagerDuty's reason. Check the routing key, and `WOKESY_PAGERDUTY__EVENTS__URL` on an EU account.
- `together with N others at level 1`: level 1 isn't empty, so a page reaches all of them at once. Fix the [escalation policy](setup.md#pagerduty).
- `it is not at level 1 of any escalation policy in use`: the schedule in `WOKESY_WAKE__SCHEDULES` is not level 1 of the policy in `WOKESY_ON_CALL__ESCALATION_POLICIES`.
- `No escalation policy is used by a service`: an id in `WOKESY_ON_CALL__ESCALATION_POLICIES` is wrong, or no service uses that policy.

## Someone shows up as the wrong person

They were matched by name, and another Zulip member has that name now. [Link them](setup.md#link-someone-wokesy-didnt-match). Each match is logged with its rule:

```sh
kubectl -n wokesy logs deployment/wokesy | grep 'matched a pagerduty user'
```
