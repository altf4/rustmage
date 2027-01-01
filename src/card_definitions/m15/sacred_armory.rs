pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 1, 0)],
    )],
    ..CardRules::EMPTY
};
