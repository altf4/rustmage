pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Black,
            3,
        ))],
    )],
    ..CardRules::EMPTY
};
