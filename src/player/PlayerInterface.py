import os

maintainer_rx = os.fdopen(3, "r")
maintainer_wx = os.fdopen(4, "w")

print("Welcome to Black Jack.")

while True:
    try:
        command = input("> ")
    except EOFError:
        break

    print(command, file=maintainer_wx, flush=True)

    if command.strip() == "exit":
        print("See you next time~")
        break

    for line in maintainer_rx:
        if line == "\n":
            break
        print(line, end="")
    else:
        break  # Maintainer disconnected

maintainer_wx.close()
maintainer_rx.close()