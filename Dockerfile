# Static build untuk menghindari dependency issues
FROM rust:1.88.0-alpine as builder

RUN apk add --no-cache \
    musl-dev \
    openssl-dev \
    openssl-libs-static \
    pkgconfig

# Set target untuk static linking
ENV RUSTFLAGS="-C target-feature=+crt-static"

WORKDIR /app

COPY . ./
RUN cargo build --release --target x86_64-unknown-linux-musl

# Runtime menggunakan scratch untuk truly minimal
FROM scratch

# Copy CA certificates
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/

# Copy static binary
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/wilaya-api /app
COPY --from=builder /app/wilayah.db /wilayah.db

EXPOSE 3000

CMD ["/app"]