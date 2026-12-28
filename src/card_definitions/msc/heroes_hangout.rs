pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Date Night",
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileTopChoosePlay {
                amount: AmountValue::Fixed(2),
                next_turn: true,
            }],
        },
        SpellMode {
            text: "Patrol Night",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 1,
                max: 2,
            }),
            program: &[
                Instruction::grow(Subject::Targets, 1, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FIRST_STRIKE,
                },
            ],
        },
    ]),
    ..CardRules::EMPTY
};
