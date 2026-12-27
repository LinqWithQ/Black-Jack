# include "Player.h"
#include <cstdint>
#include <unistd.h>
#include <chrono>

const int TIMEOUT_DURATION = 60;

Player::Player(int number, uint16_t port) {
    this->player_number = number;
    this->player_port = port;
    this->player_score = 100;
    this->last_activity_time = std::chrono::steady_clock::now();
}

int Player::get_player_number() {
    return this->player_number;
} 

uint16_t Player::get_player_port() {
    return this->player_port;
}

long Player::get_player_score() {
    return this->player_score;
}

void Player::increase_score(int score) {
    this->player_score += score;
}

void Player::decrease_score(int score) {
    this->player_score -= score;
}

void Player::update_last_activity_time() {
    this->last_activity_time = std::chrono::steady_clock::now();
}

bool Player::is_timeout() {
    return std::chrono::steady_clock::now() - last_activity_time >= std::chrono::seconds(TIMEOUT_DURATION);
}