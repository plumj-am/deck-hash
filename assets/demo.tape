Output "assets/demo.gif"

Set Shell        "bash"
Set FontFamily   "Maple Mono NF, DejaVu Sans"
Set FontSize     24
Set Width        1280
Set Height       720
Set Padding      20
Set WindowBar    ColorfulRight
Set BorderRadius 0
Set Margin       0
Set Theme        "GruvboxDarkHard"
Set TypingSpeed  40ms
Set CursorBlink  false
Set Framerate    30

Hide
Type 'export PATH="$PWD/target/release:$PWD/target/debug:$PATH"'
Enter
Type 'export PS1="\[\e[1;32m\]❯\[\e[0m\] "'
Enter
Type "clear"
Enter
Sleep 200ms
Show

Sleep 400ms
Type 'deck-hash "hello world"'
Enter
Sleep 3s

Hide
Type "clear"
Enter
Sleep 100ms
Show

Sleep 250ms
Type 'printf "shuffle me" | deck-hash --format unicode'
Enter
Sleep 3s

Hide
Type "clear"
Enter
Sleep 100ms
Show

Sleep 250ms
Type 'deck-hash --256 --jokers --avalanche "hello world"'
Enter
Sleep 3s
