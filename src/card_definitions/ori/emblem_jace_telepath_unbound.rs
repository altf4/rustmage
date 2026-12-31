pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::mill(PlayerSet::Targeted, 5)],
    }],
    ..CardRules::EMPTY
};
