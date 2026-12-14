pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Kicked,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Scry(2)],
    }],
    ..CardRules::EMPTY
};
