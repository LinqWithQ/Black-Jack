import os
import re
import socket
import time
import select

STANDARD_TIMEOUT = 0.25

player_socket = None
player_num = -1
joined = False
table_server_port = -1

def main():
    global joined, table_server_port, player_num

    print("Welcome to Black Jack.")

    while True:
        if joined:
            # communication with table server
            try:
                in_game()
            finally:
                if not quit_table():
                    if joined:
                        print("The table did not confirm your exit.")
                joined = False
                player_num = -1
                table_server_port = -1
            continue
        else:
            try:
                command = input("> ")
            except EOFError:
                break

            # communication with house server maintainer
            
            # joining table server
            join_command_pattern = r"join \d{4,5}"
            match = re.fullmatch(join_command_pattern, command)
            if match:
                match = re.search(r'-?\d+', command)
                port_number = int(match.group())
                if table_server_checker(port_number):
                    joined = True
                    table_server_port = port_number
                else:
                    print("Table server does not exist.")
                continue;
            
            # other command
            print(command, file=maintainer_wx, flush=True)

            # exit command
            if command.strip() == "exit":
                print("See you next time.")
                break

            for line in maintainer_rx:
                if line == "\n":
                    break
                print(line, end="")
            else:
                break  # Maintainer disconnected

def in_game():
    global joined
    table_server = ("127.0.0.1", table_server_port)
    prompt = f"Table {table_server_port} > "

    while True:
        try:
            command = input(prompt)
        except EOFError:
            return

        if command.strip() == "exit":
            return

        match = exchange(table_server, command.encode("utf-8"), rb"(?s).+")
        if match is None:
            print("No reply from the table. Returning to home.")
            joined = False
            return
        print(match.group(0).decode("utf-8", errors="replace"))

def exchange(target, request, pattern):
    try:
        PLAYER_SOCKET.sendto(request, target)
        deadline = time.monotonic() + STANDARD_TIMEOUT

        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return None

            if not select.select([PLAYER_SOCKET], [], [], remaining)[0]:
                return None

            reply, sender = PLAYER_SOCKET.recvfrom(1024)
            if sender != target:
                continue

            match = re.fullmatch(pattern, reply)
            if match:
                return match
    except OSError:
        return None

def quit_table() -> bool:
    target = ("127.0.0.1", table_server_port)
    return exchange(target, b"QUIT?", rb"QUIT!") is not None
    
def join_table(port: int) -> bool:
    global player_num

    target = ("127.0.0.1", port)
    match = exchange(target, b"JOIN?", rb"JOIN! (\d+)")

    if not match:
        return False

    player_num = int(match.group(1))
    return True

def table_server_checker(port: int) -> bool:
    print("list", file=maintainer_wx, flush=True)

    found = False
    for line in maintainer_rx:
        if line == "\n":
            break
        if line.startswith(f"{port}:"):
            found = True
    else:
        return False  # Maintainer disconnected

    return found and join_table(port)

def initialize_player_socket():
    global PLAYER_SOCKET, STANDARD_TIMEOUT
    UDP_IP = "127.0.0.1"
    UDP_PORT = 0

    PLAYER_SOCKET = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    PLAYER_SOCKET.bind((UDP_IP, UDP_PORT))
    PLAYER_SOCKET.settimeout(STANDARD_TIMEOUT)
    return

if  __name__ == "__main__":
    maintainer_rx = os.fdopen(3, "r")
    maintainer_wx = os.fdopen(4, "w")
    initialize_player_socket()
    main()
    maintainer_wx.close()
    maintainer_rx.close()
