// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::cycling(generic(2))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        &[Instruction::put_group_counters(
            BattlefieldGroup::OPPOSING_CREATURES,
            CounterKind::MinusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
