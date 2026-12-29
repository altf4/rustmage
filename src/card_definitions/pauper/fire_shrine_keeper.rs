pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::Red]))
        },
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[Instruction::damage(3)],
    )],
    ..CardRules::EMPTY
};
