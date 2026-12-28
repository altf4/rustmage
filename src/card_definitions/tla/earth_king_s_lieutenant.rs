pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCreatureCounters {
                creatures: CreatureSet::Matching(&[CreatureFilter {
                    subtype: Some("Ally"),
                    ..CreatureFilter::OTHER_YOURS
                }]),
                kind: CounterKind::PlusOne,
                amount: 1,
                remember: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::OtherSubtypeEntersYou("Ally"),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
