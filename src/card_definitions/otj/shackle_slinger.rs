const OPPOSING_CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: Some(2),
        },
        targets: one(OPPOSING_CREATURE),
        program: &[
            Instruction::RememberTargetTapped,
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            Instruction::Skip(1),
            Instruction::Tap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
