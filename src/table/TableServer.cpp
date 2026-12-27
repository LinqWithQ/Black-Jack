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

constexpr int PORT = 0;
constexpr int BUFFER_SIZE = 256;
constexpr int IDLE_TIMEOUT = 60;

int sockfd;
uint16_t assignedPort;
sockaddr_in house_server_addr{};

std::unordered_map<uint16_t, int> player_port_to_player_num;
std::unordered_map<int, uint16_t> player_num_to_player_port;
int next_player_number = 0;

void add_player(int player_num, uint16_t player_port) {
    player_port_to_player_num[player_port] = next_player_number;
    player_num_to_player_port[player_num] = player_port;
}

void remove_player(int player_num) {
    uint16_t player_port = player_num_to_player_port[player_num];
    player_port_to_player_num.erase(player_port);
    player_num_to_player_port.erase(player_num);
}

void remove_player(uint16_t player_port) {
    int player_num = player_port_to_player_num[player_port];
    player_port_to_player_num.erase(player_port);
    player_num_to_player_port.erase(player_num);
}

int get_port(int* sockfd, uint16_t* assignedPort) {
    *sockfd = socket(AF_INET, SOCK_DGRAM, 0);
    if (*sockfd < 0) {
        perror("Socket creation failed");
        return 1;
    }

    sockaddr_in server_addr{};
    server_addr.sin_family = AF_INET;
    server_addr.sin_addr.s_addr = INADDR_ANY;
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
    *assignedPort = ntohs(server_addr.sin_port);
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
    if (set_up_house_addr(argc, argv) || get_port(&sockfd, &assignedPort)) {
        return 1;
    }

    char buffer[BUFFER_SIZE];
    std::memset(buffer, 0, BUFFER_SIZE);

    // self terminate if idling
    timeval timeout{};
    timeout.tv_sec = IDLE_TIMEOUT;
    timeout.tv_usec = 0;
    if (setsockopt(sockfd, SOL_SOCKET, SO_RCVTIMEO,
                &timeout, sizeof(timeout)) < 0) {
        perror("Failed to set timeout");
        close(sockfd);
        return 1;
    }

    // signal house
    std::cout << assignedPort << std::endl;

    while (true) {
        sockaddr_in client_addr{};
        socklen_t client_len = sizeof(client_addr);

        ssize_t bytes_received = recvfrom(
            sockfd, buffer, BUFFER_SIZE - 1, 0,
            reinterpret_cast<sockaddr*>(&client_addr), &client_len
        );

        // checking timeout and runtime error
        if (bytes_received < 0) {
            if (errno == EINTR) {
                continue;
            }

            if (errno == EAGAIN || errno == EWOULDBLOCK) {
                // only terminate if there is no player
                if (player_num_to_player_port.empty()) {
                    std::cerr << "Idle for 1 minute. Shutting down.\n";
                    break;
                }
                continue;
}

            perror("recvfrom failed");
            close(sockfd);
            return 1;
        }

        buffer[bytes_received] = '\0';

        if (std::strcmp(buffer, "JOIN?") == 0) {
            uint16_t player_port = ntohs(client_addr.sin_port);
            add_player(next_player_number, player_port);
            std::string response = "JOIN! " + std::to_string(next_player_number++);
            sendto(
                sockfd, response.data(), response.size(), 0,
                reinterpret_cast<sockaddr*>(&client_addr), client_len
            );
            continue;
        }

        // filters non-player message
        if (!player_port_to_player_num.count(ntohs(client_addr.sin_port))) continue;

        if (std::strcmp(buffer, "QUIT?") == 0) {
            uint16_t player_port = ntohs(client_addr.sin_port);
            remove_player(player_port);
            const char* response = "QUIT!";
            sendto(
                sockfd, response, std::strlen(response), 0,
                reinterpret_cast<sockaddr*>(&client_addr), client_len
            );
            continue;
        }

        // repponse
        const char* reply = "Hello from server testing";
        sendto(
            sockfd, reply, std::strlen(reply), 0,
            reinterpret_cast<sockaddr*>(&client_addr), client_len
        );
    }

    close(sockfd);
    return 0;
}