FROM scratch AS qualified-payload
COPY .release/image/ /payload/

FROM debian:12-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e
RUN apt-get update \
    && apt-get install --no-install-recommends -y ca-certificates libdbus-1-3 \
    && rm -rf /var/lib/apt/lists/*
LABEL org.opencontainers.image.source="https://github.com/stevejuma/jj-store" \
      org.opencontainers.image.description="Authenticated native JJ server with external RustFS" \
      org.opencontainers.image.licenses="Apache-2.0"
COPY --from=qualified-payload /payload/jj-store /usr/local/bin/jj-store
COPY --from=qualified-payload /payload/web/ /usr/share/jj-store/web/
COPY --from=qualified-payload /payload/licenses/ /usr/share/licenses/jj-store/
COPY --from=qualified-payload /payload/LICENSE.md /usr/share/licenses/jj-store/LICENSE.md
USER 65532:65532
WORKDIR /var/lib/jj-store
EXPOSE 7443
STOPSIGNAL SIGTERM
ENTRYPOINT ["/usr/local/bin/jj-store"]
CMD ["run", "--config", "/var/lib/jj-store/server.toml"]
