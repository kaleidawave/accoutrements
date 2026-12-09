alias run="a run"

alias check="accoutrements run check"
alias run="accoutrements run run"
alias build="accoutrements run build"

# alias a="accoutrements"
a() {
    if [ "$1" = "cd" ]; then
        # Shift out "cd", pass remaining arguments to the binary to get the target path
        local target_dir
        target_dir=$(accoutrements pa "${@:2}")

        # If the binary returned a directory, cd into it
        if [ -n "$target_dir" ] && [ -d "$target_dir" ]; then
            cd "$target_dir"
        else
            echo "Error: Directory not found"
            return 1
        fi
    elif [ "$1" = "mkdir-move" ]; then
        # TODO "a mkdir" check exists etc
        mkdir -p "$2"
        cd "$2"
    else
        # Otherwise, pass all arguments straight through to the binary
        accoutrements "$@"
    fi
}
