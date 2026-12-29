pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                2,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Blue],
            ))
            .with_self_sacrifice(),
            &[Instruction::gain_life(2), Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
