pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SourceCombatDamageToPlayer,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Madness,
            targets: TargetPlan::NONE,
            program: &[Instruction::OfferMadnessCast(ManaCost {
                generic: 1,
                colored: [0, 0, 0, 1, 0, 0],
            })],
        },
    ],
    ..CardRules::EMPTY
};
