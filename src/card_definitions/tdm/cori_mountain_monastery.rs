pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red]))
            },
            &[Instruction::exile_and_play_through_next_turn(1)],
        ),
    ],
    entry: EntryTapped::UnlessPlainsOrIsland,
    ..CardRules::EMPTY
};
