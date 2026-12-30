pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Rouse the Party",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                1,
            )],
        ),
        SpellMode {
            text: "Set Off Traps",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[Instruction::damage(5)],
        },
    ]),

    ..CardRules::EMPTY
};
