# include "Player.h"
#include <cstdint>
#include <unistd.h>
#include <chrono>

const int TIMEOUT_DURATION = 60;

Player::Player(uint16_t port) {
    this->player_port = port;
    this->last_activity_time = std::chrono::steady_clock::now();
}

uint16_t Player::get_player_port() {
    return this->player_port;
}

void Player::update_last_activity_time() {
    this->last_activity_time = std::chrono::steady_clock::now();
}

bool Player::is_timeout() {
    return std::chrono::steady_clock::now() - last_activity_time >= std::chrono::seconds(TIMEOUT_DURATION);
}