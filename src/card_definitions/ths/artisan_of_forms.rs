pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::Any,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
            Instruction::CopyTargetRetainingThisTrigger,
        ],
    }],
    ..CardRules::EMPTY
};
