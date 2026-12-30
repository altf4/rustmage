pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)),
            &[Instruction::surveil(1)],
        ),
    ],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
