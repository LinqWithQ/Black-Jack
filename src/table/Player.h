#pragma once
#include <cstdint>
#include <unistd.h>
#include <chrono>

class Player {
    private:
        uint16_t player_port;
        std::chrono::steady_clock::time_point last_activity_time;

    public:
        Player(uint16_t);
        uint16_t get_player_port();
        void update_last_activity_time();
        bool is_timeout();
};