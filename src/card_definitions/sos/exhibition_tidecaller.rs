pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ManaSpent {
            minimum: 0,
            increment: false,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
        },
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::IfManaSpent {
                minimum: None,
                maximum: Some(4),
                skip: 1,
            },
            Instruction::mill(PlayerSet::Targeted, 3),
            Instruction::IfManaSpent {
                minimum: Some(5),
                maximum: None,
                skip: 1,
            },
            Instruction::mill(PlayerSet::Targeted, 10),
        ],
    }],
    ..CardRules::EMPTY
};
