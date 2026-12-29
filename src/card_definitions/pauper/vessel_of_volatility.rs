pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            4,
        ))],
    )],
    ..CardRules::EMPTY
};
