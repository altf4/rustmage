pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Deal 1 damage",
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(1)],
        },
        SpellMode {
            text: "Give a counter, trample, and haste",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
                },
            ],
        },
        SpellMode::untargeted(
            "Create a tapped Powerstone",
            &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(6972),
                1,
            )],
        ),
    ])])],
    ..CardRules::EMPTY
};
