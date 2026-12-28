pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::grow(Subject::Targets, -4, -4)],
    ),
    ..CardRules::EMPTY
};
