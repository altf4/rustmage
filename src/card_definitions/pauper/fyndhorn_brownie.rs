pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
