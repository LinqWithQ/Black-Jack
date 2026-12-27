import os
import re
import socket
import time
import select

maintainer_rx = os.fdopen(3, "r")
maintainer_wx = os.fdopen(4, "w")

player_num = -1
player_socket = None
joined = False
table_server_port = -1

def main():
    global joined, table_server_port

    print("Welcome to Black Jack.")

    while True:
        if joined:
            # communication with table server
            in_game()
            quit_table()
            joined = False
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

    maintainer_wx.close()
    maintainer_rx.close()

def exchange(target, request, pattern):
    player_socket.sendto(request, target)
    deadline = time.monotonic() + 0.5

    while True:
        remaining = deadline - time.monotonic()

        if remaining <= 0:
            return None

        if not select.select([player_socket], [], [], remaining)[0]:
            return None

        reply, sender = player_socket.recvfrom(1024)

        if sender != target:
            continue

        match = re.fullmatch(pattern, reply)
        if match:
            return match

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

    print("debug")
    return found and join_table(port)

def in_game():
    while True:
        print(table_server_port)
        break

def initialize_player_socket():
    global player_socket
    UDP_IP = "127.0.0.1"
    UDP_PORT = 0

    player_socket = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    player_socket.bind((UDP_IP, UDP_PORT))
    player_socket.settimeout(0.5)
    return

if  __name__ == "__main__":
    initialize_player_socket()
    main()