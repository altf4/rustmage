pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::OnlyTargeted {
                filter: &CastFilter::Any,
                target: CastTarget::Permanent {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    relation: CastRelation::You,
                    other: false,
                },
            },
            ordinal: None,
        },
        &[Instruction::CreateCopyOfCastTarget(CopyExceptions {
            remove_legendary: true,
            ..CopyExceptions::NONE
        })],
    )],
    ..CardRules::EMPTY
};
