#include "CardDeck.h"
#include <algorithm>
#include <random>
#include <vector>

CardDeck::CardDeck() {
    CardDeck(1);
}

CardDeck::CardDeck(int numDecks) {
    if (numDecks < 1) {
        numDecks = 1;
    }
    this->deckPointers = std::vector<int>(52 * numDecks);
    this->bufferDeckPointers = std::vector<int>(52 * numDecks);
    this->amountOfDecks = numDecks;
    this->deckIndex = 0;
    initializeDeck();
    shuffleDeck();
}

CardDeck::~CardDeck() {
    // No need to delete[] since we're using std::vector
}

void CardDeck::initializeDeck() {
    std::string suits[] = {"Spades", "Hearts", "Clubs", "Diamonds"};
    std::string ranks[] = {"2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A"};
    this->defaultDeck = std::vector<std::string>(52);
    for (int i = 0; i < 4; i++) {
        for (int j = 0; j < 13; j++) {
            defaultDeck[i * 13 + j] = ranks[j] + " of " + suits[i];
        }
    }
}

void CardDeck::shuffleDeck() {
    for (int i = 0; i < this->amountOfDecks; i++) {
        for (int j = 0; j < 52; j++) {
            this->deckPointers[i * 52 + j] = j;
            this->bufferDeckPointers[i * 52 + j] = j;
        }
    }

    std::random_device rd;
    std::shuffle(deckPointers.begin(), deckPointers.end(), rd);
    std::shuffle(bufferDeckPointers.begin(), bufferDeckPointers.end(), rd);
    this->deckIndex = 0;
}

std::string CardDeck::drawCard() {
    if (this->deckIndex >= this->amountOfDecks * 52 * 2) {
        shuffleDeck();
    }

    if (this->deckIndex < this->amountOfDecks * 52) {
        return this->defaultDeck[this->deckPointers[this->deckIndex++]];
    } else {
        return this->defaultDeck[this->bufferDeckPointers[this->deckIndex++ - (this->amountOfDecks * 52)]] + " (from buffer)";
    }
}