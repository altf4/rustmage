pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: Some(2),
        },
        &[
            Instruction::damage_players(PlayerSet::Opponent, 2),
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
