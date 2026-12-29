pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::Fixed([
                1, 0, 1, 0, 0, 0,
            ]))],
        ),
    ],
    ..CardRules::EMPTY
};
