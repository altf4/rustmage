pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::GREEN),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 2, 2)],
    )],
    ..CardRules::EMPTY
};
