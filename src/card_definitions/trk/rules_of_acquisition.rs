// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Follow the 3rd Rule",
            targets: one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[
                Instruction::GainControl {
                    subject: Subject::Targets,
                    controller: PlayerSet::Controller,
                },
                Instruction::Draw(PlayerSet::Opponent, AmountValue::Fixed(3)),
            ],
        },
        SpellMode {
            text: "Follow the 98th Rule",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::OPPONENT),
                TargetSpec::one(TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::YOURS
                })),
            ]),
            program: &[
                Instruction::GainControlRememberCount {
                    subject: Subject::Targets,
                    controller: PlayerSet::Targeted,
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MovedCount,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::draw(3),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
