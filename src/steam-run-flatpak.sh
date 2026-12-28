#!/bin/sh
# Steam invokes this on the host. Prepare mods in ivey's sandbox, then leave
# Steam's original game command, environment and working directory on the host.
# IVEY_HOME is exported by the generated wrapper when configured.
if [ "${IVEY_HOME+x}" = x ]; then
    prepared=$(flatpak run --env="IVEY_HOME=$IVEY_HOME" io.github.iveymm.ivey steam-prep -- "$@") && status=0 || status=$?
else
    prepared=$(flatpak run io.github.iveymm.ivey steam-prep -- "$@") && status=0 || status=$?
fi
if [ "$status" -eq 0 ] && [ "$prepared" = log ]; then
    exec "$@" -condebug
fi
exec "$@"
