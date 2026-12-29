pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            2,
        ))],
    )],
    ..CardRules::EMPTY
};
