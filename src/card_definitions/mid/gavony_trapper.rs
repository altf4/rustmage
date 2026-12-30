pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(2)),
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
