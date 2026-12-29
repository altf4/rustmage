// Complete printed behavior reviewed against full pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: true,
        },
        &[Instruction::PutDiscardCounters(CounterKind::PlusOne)],
    )],
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
