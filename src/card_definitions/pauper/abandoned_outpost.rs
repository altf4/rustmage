pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
    ],
    ..CardRules::EMPTY
};
