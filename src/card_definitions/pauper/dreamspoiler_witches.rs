pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CasterOffTurn {
                filter: &CastFilter::Any,
            },
            ordinal: None,
        },
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    }],
    ..CardRules::EMPTY
};
