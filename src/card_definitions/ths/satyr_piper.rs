pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        one(TargetRule::CREATURE),
        &[Instruction::RequireTargetsBlocked { group: 0 }],
    )],
    ..CardRules::EMPTY
};
