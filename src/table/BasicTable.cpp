#include "CardDeck.h"
#include <algorithm>
#include <cstdint>
#include <unordered_map>
#include <string>
#include <vector>
#include <unistd.h>
#include "BasicTable.h"

const char* ACCECPTED = "OK.";
const char* REJECTED = "UNKNOWN ACTION.";
const char* UNKNOWN_PLAYER = "UNKNOWN PLAYER.";
const char* WRONG_TURN = "TURN ERROR.";

BasicTable::BasicTable() {
    this->card_deck = CardDeck(1);
    this->turn = 0;
}

BasicTable::BasicTable(int number_of_deck) {
    this->card_deck = CardDeck(std::max(1, number_of_deck));
    this->turn = 0;
}

BasicTable::~BasicTable() {}

void BasicTable::reorder_player_number() {
    std::vector<int> numbers(player_port_to_player_number.size(), 0);
    uint16_t last_player_port;
    for (auto& [player_port, player_number] : player_port_to_player_number) {
        numbers[player_number] = 1;
        if (player_number == int(player_port_to_player_number.size() - 1)) {
            last_player_port = player_port;
        }
    }
    for (int i = 0; i < int(numbers.size()); i++) {
        if (not numbers[i]) {
            player_port_to_player_number[last_player_port] = i;
            break;
        }
    }
}

void BasicTable::add_player(uint16_t player_port) {
    this->player_port_to_player_number[player_port] = this->player_port_to_player_number.size();
    this->player_port_to_player_score[player_port] = 0;
    this->player_port_to_player_hands[player_port] = std::vector<std::string>();
}

void BasicTable::remove_player(uint16_t player_port) {
    this->player_port_to_player_number.erase(player_port);
    this->player_port_to_player_score.erase(player_port);
    this->player_port_to_player_hands.erase(player_port);
    reorder_player_number();
}

int BasicTable::get_turn() {
    return this->turn;
}

int BasicTable::get_player_number(uint16_t player_port) {
    return this->player_port_to_player_number[player_port];
}

std::string BasicTable::action_and_reponse(uint16_t player_port, std::string action) {
    if (player_port_to_player_number.count(player_port) == 0) {
        return UNKNOWN_PLAYER;
    }

    if (action == "exit") {
        remove_player(player_port);
        return ACCECPTED;
    } else if (action == "hit") {
        return ACCECPTED;
    } else if (action == "stay") {
        this->turn = (this->turn + 1) % player_port_to_player_hands.size();
        return ACCECPTED;
    }

    return REJECTED;
}

std::string BasicTable::get_table_view() {
    return "view~";
}