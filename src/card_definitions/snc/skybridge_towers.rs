pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLUE }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::White, ChoiceColor::Blue],
                ))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
