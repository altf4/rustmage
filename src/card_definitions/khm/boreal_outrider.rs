pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SnowManaMatchingSpellColor(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        }),
        &[Instruction::AddCastEntryCounters {
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        }],
    )],
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
