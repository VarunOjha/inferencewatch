#!/bin/sh
# Loads instance secrets, then runs the app in the requested role.
# `init` (run once by the init service) creates secrets and migrates the database.
set -eu

SECRETS=/data/instance.env

random() { head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n'; }

if [ "${1:-}" = "init" ] && [ ! -s "$SECRETS" ]; then
    # key:generate boots the whole application, which refuses to start while the
    # Reverb connection has no credentials (finding F-002), so generate with
    # broadcasting switched off for this one command.
    app_key=$(BROADCAST_CONNECTION=log inferencewatch key:generate --show)
    case "$app_key" in
        base64:?*) ;;
        *) echo "init: key:generate returned no key" >&2; exit 1 ;;
    esac
    umask 077
    printf 'APP_KEY=%s\nREVERB_APP_KEY=%s\nREVERB_APP_SECRET=%s\n' "$app_key" "$(random)" "$(random)" > "$SECRETS.tmp"
    mv "$SECRETS.tmp" "$SECRETS"
    echo '{"level":"info","message":"generated instance secrets","target":"entrypoint"}' >&2
fi

# Values set in the environment win over generated ones.
if [ -s "$SECRETS" ]; then
    while read -r line; do
        name=${line%%=*}
        value=${line#*=}
        eval "current=\${$name:-}"
        [ -n "$current" ] || export "$name=$value"
    done < "$SECRETS"
fi

if [ "${1:-}" = "init" ]; then
    inferencewatch migrate --force
    exec inferencewatch admin:ensure
fi

exec inferencewatch "$@"
