pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: 8,
            },
            ordinal: None,
        },
        targets: one(TargetRule::Creature),
        program: &[Instruction::PreventTargetsBlockingThisTurn],
    }],
    ..CardRules::EMPTY
};
