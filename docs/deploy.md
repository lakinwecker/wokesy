# Deploy

Wokesy runs as one Deployment, [`deploy/wokesy/workload.k`](../deploy/wokesy/workload.k), that reads every setting from the Secret `wokesy`. [`deploy/prod/main.k`](../deploy/prod/main.k) pins the version. Run these commands in `devenv shell` at the repository root.

## Install

1. [Set up PagerDuty and Zulip](setup.md).
2. Create the namespace and the Secret. Add a `--from-literal` for each other setting you use:

   ```sh
   kubectl create namespace wokesy
   kubectl -n wokesy create secret generic wokesy \
     --from-literal=WOKESY_ZULIP__SITE='<https://example.zulipchat.com>' \
     --from-literal=WOKESY_ZULIP__EMAIL='<bot email>' \
     --from-literal=WOKESY_ZULIP__API_KEY='<bot api key>' \
     --from-literal=WOKESY_PAGERDUTY__TOKEN='<rest api key>' \
     --from-literal=WOKESY_PAGERDUTY__EVENTS__ROUTING_KEY='<integration key>' \
     --from-literal=WOKESY_ANNOUNCEMENTS__CHANNEL='<channel>' \
     --from-literal=WOKESY_ON_CALL__ESCALATION_POLICIES='<policy id>' \
     --from-literal=WOKESY_WAKE__SCHEDULES='<empty schedule id>'
   ```

3. Apply the Deployment, and [check it](#check-it):

   ```sh
   render-manifests | kubectl -n wokesy apply -f -
   ```

4. Test it on yourself, so the test page wakes nobody else:
   1. Send `@**Wokesy** wake me for 30m`. Expect a check mark, and "On call changed" naming you at level 1. If the reply says `together with … at level 1`, level 1 isn't empty: send `@**Wokesy** stop waking me` and fix the [escalation policy](setup.md#pagerduty) before you page.
   2. Send `@**Wokesy** page wokesy test, please ignore`. Acknowledge and resolve the incident in PagerDuty at once.
   3. Send `@**Wokesy** stop waking me`.

## Release

From a clean `main` that is level with `origin/main`:

```sh
release           # the version follows from the conventional commits
release minor     # or name the bump: major, minor, patch
release v1.2.3    # or the exact version
```

CI publishes `ghcr.io/lakinwecker/wokesy:<version>` and, for a stable version, commits the new pin to `deploy/prod/main.k`. Then apply it as in step 2 below.

## Deploy a version, or roll back

1. Pin a published version, newer or older. The `Deploy` workflow commits it to `main`:

   ```sh
   deploy <version>
   ```

2. When the workflow is done, apply it:

   ```sh
   git pull
   render-manifests | kubectl -n wokesy apply -f -
   kubectl -n wokesy rollout status deployment/wokesy
   ```

A cluster that picks up new image tags by itself, such as with Flux image automation, does not read `deploy/prod/main.k`. Deploy and roll back in its configuration instead.

## Change a setting

```sh
kubectl -n wokesy patch secret wokesy --type merge -p '{"stringData":{"<NAME>":"<value>"}}'
kubectl -n wokesy rollout restart deployment/wokesy
```

To rotate a key, create the new one, set it, restart, and then revoke the old one.

## Check it

```sh
kubectl -n wokesy rollout status deployment/wokesy
kubectl -n wokesy get pods
kubectl -n wokesy logs deployment/wokesy
```

The pod is Ready while PagerDuty works. Zulip trouble shows only in the log. With `WOKESY_STATUS__CHANNEL` set, the topic `wokesy status` has each start, PagerDuty's health, and each shutdown. Then see [Troubleshooting](troubleshooting.md).

## Change the manifests

Edit the KCL in `deploy/`, never the YAML.

```sh
render-manifests                                   # print the YAML
test-manifests                                     # run the *_test.k files
render-manifests | kubeconform -strict -summary -  # validate it as CI does
```

## Stop or remove it

```sh
kubectl -n wokesy scale deployment/wokesy --replicas=0
kubectl delete namespace wokesy
```

PagerDuty carries on as it would without wokesy, and what `wake me` made still ends on time. To remove it for good, also delete the Zulip bot, and the PagerDuty key and integration.
