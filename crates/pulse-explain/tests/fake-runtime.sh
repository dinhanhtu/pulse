#!/bin/sh
# A stand-in for a local model runtime. The mode is the first argument, or, for the llama-cli
# preset (`-m MODEL ...`), the file name of the model. Static, so no test ever writes a script
# and then runs it.
mode=$1
if [ "$mode" = "-m" ]; then mode=$(basename "$2"); fi
case $mode in
ok) echo "The disk is busy; a backup is reading it." ;;
echo-args | *-echo-args) for a in "$@"; do printf 'ARG:%s\n' "$a"; done ;;
fail) echo "loading model" >&2; echo "error: unsupported vocab" >&2; exit 3 ;;
signal) kill -9 $$ ;;
sleep) exec sleep 60 ;;
empty) ;;
# One process holding memory: a forked child would not be the one that is measured.
hog) x=$(head -c 64000000 /dev/zero | tr '\0' a); while :; do :; done ;;
hostile) printf 'Answer \033]0;owned\007 \033[31mred\033[0m \342\200\256evil\n' ;;
huge) head -c 300000 /dev/zero | tr '\0' a ;;
*) echo "unknown mode $mode" >&2; exit 2 ;;
esac
