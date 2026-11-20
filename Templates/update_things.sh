#!/usr/bin/env sh
set -u

pids=''
launching=1
pending=0

launch() {
    [ "$pending" -eq 0 ] || return 0
    "$@" &
    pids="${pids} $!"
}

cancel() {
    # Finish recording PIDs if a signal arrives during startup.
    if [ "$launching" -eq 1 ]; then
        [ "$pending" -ne 0 ] || pending=$1
        return 0
    fi

    trap '' INT QUIT TERM
    for pid in $pids; do
        kill -s TERM "$pid" 2>/dev/null || :
    done
    wait
    exit "$1"
}

trap 'cancel 130' INT
trap 'cancel 131' QUIT
trap 'cancel 143' TERM


# neovim 0.12 built-in manager
# neovim 0.11 uses [vim-plug](https://github.com/junegunn/vim-plug)
launch nvim --headless -c 'lua
    if vim.fn.has("nvim-0.12") == 1 then
        vim.pack.update(nil, { force = true })
    else
        vim.cmd("PlugUpgrade")
        vim.cmd("PlugUpdate")
    end
' +TSUpdate +qall

zsh_plugins="$HOME/.oh-my-zsh/custom/plugins"
for plugin in zsh-syntax-highlighting zsh-autosuggestions; do
    launch git -C "$zsh_plugins/$plugin" pull
done
launch uv python upgrade
launch uv tool upgrade --all
launch rustup update

launching=0
[ "$pending" -eq 0 ] || cancel "$pending"

status=0
for pid in $pids; do
    wait "$pid" || status=$?
done
exit "$status"
