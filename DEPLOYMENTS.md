# Deployments

## Local (standalone sequencer, LEZ v0.4.0-rc3)

The program account ID differs per machine and per sequencer reset. It lives in `.lez/local/registry_id`
(git-ignored), written by `scripts/deploy.sh local`.

The image ID is the same everywhere: `artifacts/image_id.txt`, built by `scripts/build-guest.sh` in the
pinned container. The deploy script checks that the chain's header holds this image ID.

```sh
scripts/lez-local.sh start
scripts/build-guest.sh        # only when the guest changed
scripts/deploy.sh local
```
