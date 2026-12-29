pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            3,
        ))],
    )],
    ..CardRules::EMPTY
};
