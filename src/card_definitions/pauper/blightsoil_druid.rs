pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Green,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
