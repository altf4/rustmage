pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]))
        },
        &[
            Instruction::ActivationX,
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::ChosenX,
                result: LibraryExile::Remember,
            },
            Instruction::PutCountersOnRememberedExiles {
                kind: CounterKind::Study,
                amount: 1,
            },
            Instruction::MayReturnOwnedCounteredExileToHand(CounterKind::Study),
        ],
    )],
    ..CardRules::EMPTY
};
