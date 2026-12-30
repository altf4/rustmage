pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Attached,
            CounterKind::PlusOne,
            1,
        )],
    )],

    ..CardRules::EMPTY
};
