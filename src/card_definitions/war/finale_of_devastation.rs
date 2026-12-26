pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchLibraryAndOrGraveyardToBattlefieldUpToX(SearchFilter::Creature),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 10,
                skip: 1,
            },
            Instruction::BoostPlayerCreaturesByAmount {
                players: PlayerSet::Controller,
                amount: AmountValue::ChosenX,
                keywords: Keywords::HASTE,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
