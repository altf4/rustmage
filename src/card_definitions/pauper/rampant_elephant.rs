pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::GREEN),
        one(TargetRule::CREATURE),
        &[Instruction::RequireTargetBlockSource],
    )],
    ..CardRules::EMPTY
};
