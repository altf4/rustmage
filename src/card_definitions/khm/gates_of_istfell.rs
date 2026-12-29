pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Blue],
                ))
            },
            &[Instruction::gain_life(2), Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
