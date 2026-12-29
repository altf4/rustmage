pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Strengthen your creatures",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                1,
            )],
        },
        SpellMode {
            text: "Destroy a large creature",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
