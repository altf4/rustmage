pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Artifact,
            ordinal: None,
        },
        targets: one(TargetRule::Creature),
        program: &[Instruction::May { skip: 1 }, Instruction::Untap],
    }],
    ..CardRules::EMPTY
};
