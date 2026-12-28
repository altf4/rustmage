pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::WithoutColors(4),
            }),
            TargetSpec::one(object(2)),
        ]),
        &[Instruction::DestroyWithoutRegeneration],
    ),
    ..CardRules::EMPTY
};
