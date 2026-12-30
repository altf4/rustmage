pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Strengthen your creatures",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                1,
            )],
        ),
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
