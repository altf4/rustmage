pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Knight"),
                    basic: false,
                    other: true,
                    cards_only: false,
                })),
                minimum: 1,
                skip: 1,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    }],
    ..CardRules::EMPTY
};
