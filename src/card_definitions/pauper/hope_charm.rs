pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gains first strike until end of turn.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            }],
        },
        SpellMode {
            text: "Target player gains 2 life.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::GainLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
        SpellMode {
            text: "Destroy target Aura.",
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Aura"),
            }),
            program: &[Instruction::Destroy],
        },
    ]),
    ..CardRules::EMPTY
};
