pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Black,
            2,
        ))],
    )],
    ..CardRules::EMPTY
};
