pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::PROTECTION_MULTICOLORED),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 3 },
                Instruction::DiscardOneReflexiveManaValue(1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MovedCount,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::SacrificeSourceByController,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::ManaValueAtMost {
                base: &TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::OPPONENTS
                }),
                amount: AmountValue::DiscardedCardManaValue,
                maximum: None,
            }),
            program: &[Instruction::Destroy],
        },
    ],
    ..CardRules::EMPTY
};
