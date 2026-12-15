pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(2)],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
