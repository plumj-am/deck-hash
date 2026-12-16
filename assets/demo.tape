Output "assets/demo.gif"

Set Shell        "bash"
Set FontFamily   "Maple Mono NF, DejaVu Sans"
Set FontSize     14
Set Width        1080
Set Height       655
Set Padding      10
Set WindowBar    ColorfulRight
Set BorderRadius 0
Set Margin       0
Set Theme        "GruvboxDarkHard"
Set TypingSpeed  40ms
Set Framerate    60

Hide
Type 'export PATH="$PWD/target/release:$PWD/target/debug:$PATH"'
Enter
Type 'export PS1="\[\e[1;32m\]❯\[\e[0m\] "'
Enter
Type "clear; PROMPT_COMMAND='PROMPT_COMMAND=echo'"
Enter
Sleep 200ms
Show

Sleep 500ms
Type 'deck-hash "hello world"'
Enter
Sleep 3s

Type 'deck-hash --256 --jokers --avalanche "hello world"'
Enter
Sleep 3s

Type 'printf "shuffle me" | deck-hash --format unicode'
Enter
Sleep 5s
