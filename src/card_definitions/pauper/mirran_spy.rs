pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Artifact,
            ordinal: None,
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::may(1), Instruction::Untap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
