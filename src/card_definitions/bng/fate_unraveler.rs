pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::Opponent,
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::DrawingPlayer, 1)],
    )],
    ..CardRules::EMPTY
};
