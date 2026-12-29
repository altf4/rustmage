pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::FLYING,
                )),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::FIRST_STRIKE,
                )),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::DOUBLE_STRIKE,
                )),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DOUBLE_STRIKE,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::DEATHTOUCH,
                )),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DEATHTOUCH,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::INDESTRUCTIBLE,
                )),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::LIFELINK,
                )),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::LIFELINK,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::MENACE,
                )),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::MENACE,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                    Keywords::TRAMPLE,
                )),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
        ],
    }],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
