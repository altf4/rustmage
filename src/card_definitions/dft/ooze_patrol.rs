// Count the full current graveyard after milling, with artifact/creature union deduplication.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    CREATURE_KIND | ARTIFACT_KIND,
                ))),
            },
        ],
    }],
    ..CardRules::EMPTY
};
