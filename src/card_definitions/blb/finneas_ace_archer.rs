const KEYWORDS: Keywords = Keywords::REACH.union(Keywords::VIGILANCE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: KEYWORDS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCreatureCounters {
                creatures: CreatureSet::Matching(&[
                    CreatureFilter {
                        tokens: Some(true),
                        ..CreatureFilter::OTHER_YOURS
                    },
                    CreatureFilter {
                        subtype: Some("Rabbit"),
                        ..CreatureFilter::OTHER_YOURS
                    },
                ]),
                kind: CounterKind::PlusOne,
                amount: 1,
                remember: false,
            },
            Instruction::If {
                guard: StepGuard::Threshold {
                    value: StepValue::TotalCreaturePower,
                    minimum: Some(10),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
