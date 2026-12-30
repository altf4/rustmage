pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ManaSpent {
            minimum: 0,
            increment: false,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
        },
        &[
            Instruction::IfManaSpent {
                minimum: None,
                maximum: Some(4),
                skip: 1,
            },
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::IfManaSpent {
                minimum: Some(5),
                maximum: None,
                skip: 1,
            },
            Instruction::damage_players(PlayerSet::Opponent, 3),
        ],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
