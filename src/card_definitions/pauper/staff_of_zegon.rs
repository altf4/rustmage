pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(3)),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -2, 0)],
    )],
    ..CardRules::EMPTY
};
