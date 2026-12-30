pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(6)).with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -5, -5)],
    )],
    ..CardRules::EMPTY
};
