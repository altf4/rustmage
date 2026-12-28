pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Rouse the Party",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_creatures(CreatureSet::YOURS, 1, 1)],
        },
        SpellMode {
            text: "Set Off Traps",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[Instruction::Damage(5)],
        },
    ]),

    ..CardRules::EMPTY
};
