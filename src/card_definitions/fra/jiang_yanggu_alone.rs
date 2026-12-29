// Direct Oracle and pinned XMage behavior; gated pending integration validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksPlayerAlone,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::discard(1),
            Instruction::draw(1),
            Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::CardsDiscardedThisTurn),
            },
        ],
    }],
    ..CardRules::EMPTY
};
