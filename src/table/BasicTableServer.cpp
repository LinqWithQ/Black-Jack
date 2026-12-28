#include <cstdint>
#include <iostream>
#include <cstring>
#include <string>
#include <netinet/in.h>
#include <sys/types.h>
#include <unistd.h>
#include <arpa/inet.h>
#include <sys/socket.h>
#include <unordered_map>
#include <sys/time.h>
#include <cerrno>
#include <chrono>
#include <vector>
#include "Player.h"

constexpr int PORT = 0;
constexpr int BUFFER_SIZE = 256;
constexpr int LOOP_DURATION = 1;

int sockfd;
uint16_t assigned_port;
sockaddr_in house_server_addr{};

std::unordered_map<uint16_t, int> player_port_to_player_number;
std::unordered_map<int, Player> player_number_to_player_object;
int next_player_number = 0;

void update_player_last_activity_time(int player_number) {
    player_number_to_player_object.at(player_number).update_last_activity_time();
}

void update_player_last_activity_time(uint16_t player_port) {
    update_player_last_activity_time(player_port_to_player_number[player_port]);
}
void add_player(int player_num, uint16_t player_port) {
    player_port_to_player_number[player_port] = player_num;
    player_number_to_player_object.emplace(player_num, Player(player_num, player_port));
}

void remove_player(int player_num) {
    auto player = player_number_to_player_object.find(player_num);
    if (player == player_number_to_player_object.end()) return;

    player_port_to_player_number.erase(player->second.get_player_port());
    player_number_to_player_object.erase(player);
}

void remove_player(uint16_t player_port) {
    int player_num = player_port_to_player_number[player_port];
    player_port_to_player_number.erase(player_port);
    player_number_to_player_object.erase(player_num);
}

void player_joining(sockaddr_in client_addr, socklen_t client_len) {
    std::string response;
    uint16_t player_port = ntohs(client_addr.sin_port);
    if (!player_port_to_player_number.count(player_port)) {
        add_player(next_player_number, player_port);
        response = "JOIN! " + std::to_string(next_player_number++);
    } else {
        response = "JOIN! " + std::to_string(player_port_to_player_number[player_port]);
    }
    sendto(
        sockfd, response.data(), response.size(), 0,
        reinterpret_cast<sockaddr*>(&client_addr), client_len
    );
}

void player_quiting(sockaddr_in client_addr, socklen_t client_len, std::chrono::steady_clock::time_point& empty_since) {
    uint16_t player_port = ntohs(client_addr.sin_port);
    remove_player(player_port);
    const char* response = "QUIT!";
    sendto(
        sockfd, response, std::strlen(response), 0,
        reinterpret_cast<sockaddr*>(&client_addr), client_len
    );

    // check if there is no player left
    if (player_port_to_player_number.empty()) {
        empty_since = std::chrono::steady_clock::now();
    }
}

int get_port(int* sockfd, uint16_t* assigned_port) {
    *sockfd = socket(AF_INET, SOCK_DGRAM, 0);
    if (*sockfd < 0) {
        perror("Socket creation failed");
        return 1;
    }

    sockaddr_in server_addr{};
    server_addr.sin_family = AF_INET;
    server_addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    server_addr.sin_port = htons(PORT);
    if (bind(*sockfd, reinterpret_cast<sockaddr*>(&server_addr), sizeof(server_addr)) < 0) {
        perror("Bind failed");
        close(*sockfd);
        return 1;
    }

    socklen_t addr_len = sizeof(server_addr);
    if (getsockname(*sockfd, reinterpret_cast<sockaddr*>(&server_addr),
                    &addr_len) < 0) {
        perror("getsockname failed");
        close(*sockfd);
        return 1;
    }
    *assigned_port = ntohs(server_addr.sin_port);
    return 0;
}

int set_up_house_addr(int argc, char* argv[]) {
    if (argc != 2) {
        std::cerr << "Usage: " << argv[0] << " <house_port>\n";
        return 1;
    }

    // house server's addr
    uint16_t house_server_port = static_cast<uint16_t>(std::stoi(argv[1]));
    house_server_addr.sin_family = AF_INET;
    house_server_addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    house_server_addr.sin_port = htons(house_server_port);
    return 0;
}

int main(int argc, char* argv[]) {
    if (set_up_house_addr(argc, argv) || get_port(&sockfd, &assigned_port)) {
        return 1;
    }

    char buffer[BUFFER_SIZE];
    std::memset(buffer, 0, BUFFER_SIZE);

    // setting max loop duration
    timeval timeout{};
    timeout.tv_sec = LOOP_DURATION;
    timeout.tv_usec = 0;
    if (setsockopt(sockfd, SOL_SOCKET, SO_RCVTIMEO,
                &timeout, sizeof(timeout)) < 0) {
        perror("Failed to set timeout");
        close(sockfd);
        return 1;
    }

    // signal house
    std::cout << assigned_port << std::endl;

    auto empty_since = std::chrono::steady_clock::now();
    while (true) {
        // self terminating
        auto elapsed = std::chrono::steady_clock::now() - empty_since;
        if (player_number_to_player_object.empty() && elapsed >= std::chrono::seconds(60)) {
            std::cerr << "Idle for 1 minute. Shutting down.\n";
            break;
        } 

        // kick idle players
        std::vector<int> idle_players;
        for (auto& [player_number, player] : player_number_to_player_object) {
            if (player.is_timeout()) {
                idle_players.push_back(player_number);
            }
        }
        for (int player_number : idle_players) {
            remove_player(player_number);
        }
        if (player_port_to_player_number.empty()) {
        empty_since = std::chrono::steady_clock::now();
        }

        sockaddr_in client_addr{};
        socklen_t client_len = sizeof(client_addr);

        ssize_t bytes_received = recvfrom(
            sockfd, buffer, BUFFER_SIZE - 1, 0,
            reinterpret_cast<sockaddr*>(&client_addr), &client_len
        );

        // restart the loop if timeout
        if (bytes_received < 0) {
            if (errno == EINTR) {
                continue;
            }

            if (errno == EAGAIN || errno == EWOULDBLOCK) {
                continue;
            }

            perror("recvfrom failed");
            close(sockfd);
            return 1;
        }

        buffer[bytes_received] = '\0';

        // filter incoming packages from the internet
        if (client_addr.sin_addr.s_addr != htonl(INADDR_LOOPBACK)) {
            continue;
        }

        // join
        if (std::strcmp(buffer, "JOIN?") == 0) {
            player_joining(client_addr, client_len);
            continue;
        }

        // filters non-player message
        if (!player_port_to_player_number.count(ntohs(client_addr.sin_port))) continue;

        // update player last activity time
        update_player_last_activity_time(ntohs(client_addr.sin_port));

        // quit
        if (std::strcmp(buffer, "QUIT?") == 0) {
            player_quiting(client_addr, client_len, empty_since);
            continue;
        }

        // repponse
        const char* reply = "Hello from server testing.";
        sendto(
            sockfd, reply, std::strlen(reply), 0,
            reinterpret_cast<sockaddr*>(&client_addr), client_len
        );
    }

    close(sockfd);
    return 0;
}
