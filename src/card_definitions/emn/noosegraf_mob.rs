pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 5,
        loyalty: 0,
        lore: 0,
        minus_one: 0,
        stun: 0,
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[
            Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::PlusOne,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
        ],
    )],
    ..CardRules::EMPTY
};
