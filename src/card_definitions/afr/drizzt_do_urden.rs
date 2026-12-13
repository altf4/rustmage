pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::DOUBLE_STRIKE,
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(8688),
                amount: 1,
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDiesWithPowerGreaterThanSource,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::DeathPowerAboveSource,
            }],
        },
    ],
    ..CardRules::EMPTY
};
