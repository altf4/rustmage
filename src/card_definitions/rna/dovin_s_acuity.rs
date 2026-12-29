pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::gain_life(2), Instruction::draw(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CasterMainPhase {
                    filter: &CastFilter::Instant,
                },
                ordinal: None,
            },
            &[
                Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
