#pragma once
#include <cstdint>
#include <unistd.h>
#include <chrono>

class Player {
    private:
        int player_number;
        uint16_t player_port;
        long player_score;
        std::chrono::steady_clock::time_point last_activity_time;

    public:
        Player(int number, uint16_t port);
        int get_player_number();
        uint16_t get_player_port();
        long get_player_score();
        void increase_score(int score);
        void decrease_score(int score);
        void update_last_activity_time();
        bool is_timeout();
};