pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CasterOffTurn {
                filter: &CastFilter::Any,
            },
            ordinal: Some(1),
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::scry(1),
        ],
    }],
    ..CardRules::EMPTY
};
