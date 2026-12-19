#!/usr/bin/env bash
# SSH-018 end-to-end fixture for CI (Linux runner only): a real Xvfb display with MIT-MAGIC-COOKIE-1 access control
# and a second OpenSSH sshd on 127.0.0.1:2222 with X11Forwarding and xauth. Everything lives in $RUNNER_TEMP and
# disappears with the runner; the cookie and keys are throwaway values made here. Writes the variables the
# `x11_e2e` tests read to $GITHUB_ENV.
set -euo pipefail

sudo apt-get install -y -qq --no-install-recommends openssh-server xauth xvfb x11-utils >/dev/null

work="$RUNNER_TEMP/x11-e2e"
mkdir -p "$work"
chmod 700 "$work"

# --- Xvfb on :99 with access control on (only clients with the cookie get in) ---
auth="$work/Xauthority"
: > "$auth"
xauth -f "$auth" add ":99" MIT-MAGIC-COOKIE-1 "$(openssl rand -hex 16)"
# -noreset: by default an X server with no clients left resets and forgets every cookie made by `xauth generate`
# (the SECURITY extension's authorizations), which a desktop session, always having clients, never does.
Xvfb :99 -screen 0 1234x567x24 -auth "$auth" -nolisten tcp -noreset >"$work/xvfb.log" 2>&1 &
for _ in $(seq 1 50); do
  [ -S /tmp/.X11-unix/X99 ] && break
  sleep 0.1
done
DISPLAY=:99 XAUTHORITY="$auth" xdpyinfo >/dev/null
echo "Xvfb is up; its extensions:"
DISPLAY=:99 XAUTHORITY="$auth" xdpyinfo -queryExtensions | grep -E '^ +(SECURITY|XTEST)' || true
# Diagnostic: a cookie made by `xauth generate` (trusted / untrusted, with and without a timeout) opens the display;
# untrusted clients don't see XTEST.
for args in "trusted" "untrusted" "untrusted timeout 120"; do
  ut="$work/gen.auth"
  rm -f "$ut"
  # shellcheck disable=SC2086
  if XAUTHORITY="$auth" xauth -f "$ut" generate :99 MIT-MAGIC-COOKIE-1 $args 2>&1; then
    echo "generate $args -> $(xauth -f "$ut" list | sed 's/[0-9a-f]\{32\}$/<cookie>/')"
    DISPLAY=:99 XAUTHORITY="$ut" xwininfo -root 2>&1 | grep -E 'Width|rror|unable' || true
    DISPLAY=:99 XAUTHORITY="$ut" xdpyinfo -queryExtensions 2>&1 | grep -E 'XTEST|rror|unable|Invalid' || true
  fi
done
rm -f "$work/gen.auth"
# Without the cookie the display must refuse: proves access control is on.
if DISPLAY=:99 XAUTHORITY=/dev/null xdpyinfo >/dev/null 2>&1; then
  echo "Xvfb accepted a client without the cookie" >&2
  exit 1
fi

# --- sshd on 127.0.0.1:2222, key-only, X11 forwarding on ---
ssh-keygen -q -t ed25519 -N '' -f "$work/host_key"
ssh-keygen -q -t ed25519 -N '' -f "$work/client_key"
mkdir -p ~/.ssh
chmod 700 ~/.ssh
cat "$work/client_key.pub" >> ~/.ssh/authorized_keys
chmod 600 ~/.ssh/authorized_keys
cat > "$work/sshd_config" <<CFG
Port 2222
ListenAddress 127.0.0.1
HostKey $work/host_key
PidFile $work/sshd.pid
AuthorizedKeysFile .ssh/authorized_keys
PubkeyAuthentication yes
PasswordAuthentication no
KbdInteractiveAuthentication no
UsePAM yes
AllowUsers $USER
X11Forwarding yes
X11UseLocalhost yes
X11DisplayOffset 10
XAuthLocation /usr/bin/xauth
PrintMotd no
CFG
sudo mkdir -p /run/sshd
sudo /usr/sbin/sshd -t -f "$work/sshd_config"
sudo /usr/sbin/sshd -f "$work/sshd_config" -E "$work/sshd.log"
for _ in $(seq 1 50); do
  ss -ltn | grep -q '127.0.0.1:2222 ' && break
  sleep 0.1
done
# The system OpenSSH engine verifies the host key against ~/.ssh/known_hosts like any ssh.
ssh-keyscan -p 2222 -t ed25519 127.0.0.1 2>/dev/null >> ~/.ssh/known_hosts

{
  echo "MyTerm_X11_E2E=1"
  echo "MyTerm_X11_E2E_PORT=2222"
  echo "MyTerm_X11_E2E_USER=$USER"
  echo "MyTerm_X11_E2E_KEY=$work/client_key"
  echo "MyTerm_X11_E2E_SSHD_LOG=$work/sshd.log"
  echo "DISPLAY=:99"
  echo "XAUTHORITY=$auth"
} >> "$GITHUB_ENV"
echo "fixture ready"
