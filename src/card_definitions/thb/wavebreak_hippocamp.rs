pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CasterOffTurn {
                filter: &CastFilter::Any,
            },
            ordinal: Some(1),
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
