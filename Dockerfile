FROM scratch AS qualified-payload
COPY .release/image/ /payload/

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS runtime-libs
RUN apt-get update \
    && apt-get install --no-install-recommends --yes \
      libcap2 \
      libdbus-1-3 \
      libgcrypt20 \
      libgpg-error0 \
      liblz4-1 \
      liblzma5 \
      libsystemd0 \
      libzstd1 \
    && mkdir /runtime-libs \
    && for library in \
      libcap.so.2 \
      libdbus-1.so.3 \
      libgcrypt.so.20 \
      libgpg-error.so.0 \
      liblz4.so.1 \
      liblzma.so.5 \
      libsystemd.so.0 \
      libzstd.so.1; do \
      path="$(ldconfig -p | awk -v name="$library" '$1 == name { print $NF; exit }')"; \
      test -n "$path"; \
      cp --dereference --parents "$path" /runtime-libs; \
    done

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
LABEL org.opencontainers.image.source="https://github.com/stevejuma/jj-store" \
      org.opencontainers.image.description="Authenticated native JJ server with embedded RustFS" \
      org.opencontainers.image.licenses="Apache-2.0"
COPY --from=qualified-payload /payload/jj-store /usr/local/bin/jj-store
COPY --from=qualified-payload /payload/jj-store-jj /usr/local/bin/jj-store-jj
COPY --from=qualified-payload /payload/lapis-acp /usr/local/bin/lapis-acp
COPY --from=qualified-payload /payload/jj-store-rustfs /usr/local/bin/jj-store-rustfs
COPY --from=qualified-payload /payload/web/ /usr/share/jj-store/web/
COPY --from=qualified-payload /payload/licenses/ /usr/share/licenses/jj-store/
COPY --from=qualified-payload /payload/LICENSE.md /usr/share/licenses/jj-store/LICENSE.md
COPY --from=runtime-libs /runtime-libs/ /
COPY --chown=65532:65532 --from=qualified-payload /payload/data/ /data/
USER 65532:65532
WORKDIR /data
ENV JJ_STORE_ACP_EXECUTABLE=/usr/local/bin/lapis-acp \
    JJ_STORE_AGENT_JJ_EXECUTABLE=/usr/local/bin/jj-store-jj
VOLUME ["/data"]
EXPOSE 8080
STOPSIGNAL SIGTERM
HEALTHCHECK --interval=10s --timeout=5s --start-period=120s --retries=6 \
  CMD ["/usr/local/bin/jj-store", "healthcheck", "--config", "/data/jj-store/server.toml"]
ENTRYPOINT ["/usr/local/bin/jj-store"]
CMD ["serve-hosted"]
