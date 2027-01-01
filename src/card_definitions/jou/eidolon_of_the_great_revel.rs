pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::ManaValueMaximum {
                filter: &CastFilter::Any,
                maximum: 3,
            },
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::CastingPlayer, 2)],
    )],
    ..CardRules::EMPTY
};
