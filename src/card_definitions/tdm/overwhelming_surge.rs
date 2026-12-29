// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Overwhelming Surge deals 3 damage to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(3)],
        },
        SpellMode {
            text: "Destroy target noncreature artifact.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::ARTIFACT,
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::ARTIFACT,
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                }),
            ]),
            program: &[
                Instruction::damage(3),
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
