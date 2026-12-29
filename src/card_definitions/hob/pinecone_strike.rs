// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Pinecone Strike deals 3 damage to target creature. If that creature would die this turn, exile it instead.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(3), Instruction::ExileIfDiesThisTurn],
        },
        SpellMode {
            text: "Destroy target artifact token.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::ARTIFACT,
                predicate: &TargetPredicate::Token,
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::ARTIFACT,
                    predicate: &TargetPredicate::Token,
                }),
            ]),
            program: &[
                Instruction::damage(3),
                Instruction::ExileIfDiesThisTurn,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
    ]),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
