pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Attacking,
        })),
        &[Instruction::Destroy, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
