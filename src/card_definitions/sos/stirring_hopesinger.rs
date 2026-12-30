pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::InstantSorcery,
                target: CastTarget::Creature(CastRelation::Any),
            },
            ordinal: None,
        },
        &[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_CREATURES,
            CounterKind::PlusOne,
            1,
        )],
    )],
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};
