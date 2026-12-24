# Loads the .env at the repo root, plus two helpers. Usage: . "$(dirname "$0")/env.sh"
# Variables already set in the environment win over .env, so a run can be redirected:
#   KERNEL_DOWNSTREAM_DIR=/tmp/k scripts/build-kernel
HANOIP_ROOT=$(cd "$(dirname "$0")/.." && pwd)
if [ ! -f "$HANOIP_ROOT/.env" ]; then
	echo "Missing $HANOIP_ROOT/.env (install -m 600 .env.example .env, then fill it in)." >&2
	exit 1
fi
chmod go= "$HANOIP_ROOT/.env" 2>/dev/null || true # it holds passwords, and a plain cp leaves it readable by other users
# Never trace this eval: under sh -x it printed every value of .env, passwords included (docs/PITFALLS.md).
case $- in *x*) set +x; _hanoip_xtrace=1 ;; *) _hanoip_xtrace= ;; esac
eval "$(sed -n -E 's/^([A-Za-z_][A-Za-z0-9_]*)=(.*)$/export \1="${\1:-\2}"/p' "$HANOIP_ROOT/.env")"
[ -z "$_hanoip_xtrace" ] || set -x

# hide_secrets: call it before the first line that expands a password, or `sh -x` prints it.
hide_secrets() {
	case $- in *x*) set +x; echo "tracing is off from here on: a password follows" >&2 ;; esac
}

# run CMD...: execute, or only print it when DRY_RUN is set.
run() {
	if [ -n "${DRY_RUN:-}" ]; then printf '+ %s\n' "$*"; else "$@"; fi
}

# stage_dir: a new private folder in the login user's home on the phone, for files that root reads afterwards. Never a fixed
# name in /tmp or /var/tmp: any local process can own that name first and swap the file (docs/PITFALLS.md).
stage_dir() {
	_stage=$("$HANOIP_ROOT/scripts/hanoip-ssh" 'mktemp -d "$HOME/.hanoip-stage.XXXXXX"') || return 1
	case $_stage in
	/*/.hanoip-stage.??????) echo "$_stage" ;;
	*) echo "stage_dir: the phone answered '$_stage', expected a path like /home/USER/.hanoip-stage.XXXXXX" >&2; return 1 ;;
	esac
}

# confirm "question": ask y/N; ASSUME_YES=1 (or DRY_RUN) skips the question.
confirm() {
	[ -n "${ASSUME_YES:-}${DRY_RUN:-}" ] && return 0
	printf '%s [y/N] ' "$1"
	read -r answer
	[ "$answer" = y ] || [ "$answer" = Y ]
}
