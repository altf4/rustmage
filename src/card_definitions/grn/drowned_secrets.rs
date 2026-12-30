pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::BLUE,
            },
            ordinal: None,
        },
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::mill(PlayerSet::Targeted, 2)],
    }],
    ..CardRules::EMPTY
};
