pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    }],
    ..CardRules::EMPTY
};
