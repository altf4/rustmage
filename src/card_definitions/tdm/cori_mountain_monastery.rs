pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
            &[Instruction::exile_and_play_through_next_turn(1)],
        ),
    ],
    entry: EntryTapped::UnlessPlainsOrIsland,
    ..CardRules::EMPTY
};
