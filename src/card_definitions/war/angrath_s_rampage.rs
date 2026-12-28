pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player sacrifices an artifact.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter::ARTIFACT,
                1,
            )],
        },
        SpellMode {
            text: "Target player sacrifices a creature.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter::CREATURE,
                1,
            )],
        },
        SpellMode {
            text: "Target player sacrifices a planeswalker.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter {
                    kinds: 64,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
