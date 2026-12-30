// Each off-turn cast damages the actual caster.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::CasterOffTurn {
                filter: &CastFilter::Any,
            },
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::CastingPlayer, 4)],
    )],
    ..CardRules::EMPTY
};
