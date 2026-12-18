#pragma once
#include <vector>
#include <string>

class CardDeck {
    private:
        std::vector<std::string> defaultDeck;
        std::vector<int> deckPointers;
        std::vector<int> bufferDeckPointers;
        int amountOfDecks;
        int deckIndex;
        void initializeDeck();

    public:
        CardDeck();
        CardDeck(int numDecks);
        ~CardDeck();
        void shuffleDeck();
        std::string drawCard();
};
