pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            3,
        ))],
    )],
    ..CardRules::EMPTY
};
