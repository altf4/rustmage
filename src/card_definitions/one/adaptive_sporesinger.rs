pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Target creature gets +2/+2 and gains vigilance until end of turn.",
                targets: one(TargetRule::Creature),
                program: &[
                    Instruction::Grow {
                        subject: Subject::Targets,
                        power: 2,
                        toughness: 2,
                    },
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::VIGILANCE,
                    },
                ],
            },
            SpellMode {
                text: "Proliferate.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
