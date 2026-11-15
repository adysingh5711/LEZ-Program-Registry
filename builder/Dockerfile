# Template for a custom builder image. The default build (`lez-registry build`) uses the stock
# pinned image directly through `cargo risczero build`; use this only to add system packages a
# guest needs. Keep the tag equal to BUILDER_TAG in pins.conf, because the tag fixes the toolchain
# and so the image id. Build: docker build --build-arg BUILDER_TAG=$BUILDER_TAG -t my-builder builder/
ARG BUILDER_TAG=r0.1.91.1
FROM risczero/risc0-guest-builder:${BUILDER_TAG}
RUN useradd --create-home --uid 10001 builder
USER builder
WORKDIR /src
