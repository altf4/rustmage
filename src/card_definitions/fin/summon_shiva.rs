pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::TappedCount(CountFilter::battlefield(
                    CastRelation::Opponent,
                    CREATURE_KIND,
                ))),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
