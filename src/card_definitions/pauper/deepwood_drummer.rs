pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 2, 2)],
    )],
    ..CardRules::EMPTY
};
