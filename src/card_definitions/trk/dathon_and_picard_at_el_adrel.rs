// Pinned Oracle and complete XMage class: the two modes have disjoint targets.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Temba, His Arms Wide",
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::grow(Subject::Targets, 3, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        },
        SpellMode {
            text: "Shaka, When the Walls Fell",
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    kinds: 16 | 32,
                    tokens: Some(false),
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
