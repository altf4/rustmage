pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchLibraryGraveyardCreaturesDifferentNamesUpToX(SearchSpec {
                filter: SearchFilter::Creature,
                maximum: 4,
                destination: SearchDestination::OpponentChosenShuffleRestBattlefield { shuffle: 2 },
                tapped: false,
                reveal: true,
            }),
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
