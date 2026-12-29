pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
