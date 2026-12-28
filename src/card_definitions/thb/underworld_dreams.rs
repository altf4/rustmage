pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::Opponent,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::DrawingPlayer, 1)],
    }],
    ..CardRules::EMPTY
};
