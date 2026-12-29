pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: true,
        },
        &[Instruction::PutDiscardCounters(CounterKind::PlusOne)],
    )],
    activated: &[ActivatedAbility::cycling(generic(2))],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
