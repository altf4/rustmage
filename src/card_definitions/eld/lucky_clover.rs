pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Adventure"),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::COPY_SPELL],
    }],
    ..CardRules::EMPTY
};
