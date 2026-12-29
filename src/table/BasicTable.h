#pragma once
#include "CardDeck.h"
#include <cstdint>
#include <sys/types.h>
#include <unordered_map>
#include <string>
#include <vector>
#include <unistd.h>

class BasicTable {
    private:
        CardDeck card_deck;
        int turn;
        std::vector<std::string> dealer_hand;
        std::unordered_map<uint16_t, std::vector<std::string>> player_port_to_player_hands;
        std::unordered_map<uint16_t, int> player_port_to_player_score;
        std::unordered_map<uint16_t, int> player_port_to_player_number;
        std::unordered_map<uint16_t, int> player_port_to_player_bet;
        void reorder_player_number();

    public:
        BasicTable();
        BasicTable(int);
        ~BasicTable(); 
        void add_player(uint16_t);
        void remove_player(uint16_t);
        int get_turn();
        int get_player_number(uint16_t);
        std::string action_and_reponse(uint16_t, std::string);
        std::string get_table_view();
};