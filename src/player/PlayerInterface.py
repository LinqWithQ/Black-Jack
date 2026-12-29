import os
import re
import sys
import socket
import time
import select

STANDARD_TIMEOUT = 0.25

PLAYER_SOCKET = None
PLAYER_NUMBER = -1
JOINED = False
TABLE_SERVER_PORT = -1
TABLE_SERVER_REPLY_PATTERN = rb"(?s)REPLY: .+"
BUFFER_SIZE = 1024

def main():
    global JOINED, TABLE_SERVER_PORT, PLAYER_NUMBER
    print("Welcome to Black Jack.")
    while True:
        if JOINED:
            # communication with table server
            try:
                in_game()
            finally:
                if not quit_table():
                    if JOINED:
                        print("The table did not confirm your exit.")
                JOINED = False
                PLAYER_NUMBER = -1
                TABLE_SERVER_PORT = -1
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
                    JOINED = True
                    TABLE_SERVER_PORT = port_number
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
    global JOINED, TABLE_SERVER_PORT, TABLE_SERVER_REPLY_PATTERN
    table_server = ("127.0.0.1", TABLE_SERVER_PORT)
    prompt = f"Table {TABLE_SERVER_PORT} > "

    inputs = [PLAYER_SOCKET, sys.stdin]

    while inputs:
        print(prompt, end="", flush=True)
        readable, _, exceptional = select.select(inputs, [], inputs)
        for source in readable:
            if source is PLAYER_SOCKET:
                message, sender = PLAYER_SOCKET.recvfrom(BUFFER_SIZE)
                if sender != table_server: 
                    continue
                print(message.decode("utf-8"))
            else:
                try:
                    command = input()
                except EOFError:
                    return

                if command.strip() == "exit":
                    return

                match = exchange(table_server, command.encode("utf-8"), TABLE_SERVER_REPLY_PATTERN)
                if match is None:
                    print("No reply from the table. Returning to home.")
                    JOINED = False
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

            reply, sender = PLAYER_SOCKET.recvfrom(BUFFER_SIZE)
            if sender != target:
                continue

            match = re.fullmatch(pattern, reply)
            if match:
                return match
    except OSError:
        return None

def quit_table() -> bool:
    global TABLE_SERVER_PORT
    target = ("127.0.0.1", TABLE_SERVER_PORT)
    return exchange(target, b"QUIT?", rb"QUIT!") is not None
    
def join_table(port: int) -> bool:
    target = ("127.0.0.1", port)
    match = exchange(target, b"JOIN?", rb"JOIN!")

    if not match:
        return False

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
