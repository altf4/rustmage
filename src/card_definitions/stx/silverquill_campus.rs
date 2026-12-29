pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLACK }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            &[Instruction::scry(1)],
        ),
    ],
    ..CardRules::EMPTY
};
