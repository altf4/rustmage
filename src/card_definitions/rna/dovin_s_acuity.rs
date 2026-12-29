pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(2), Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CasterMainPhase {
                    filter: &CastFilter::Instant,
                },
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        },
    ],
    ..CardRules::EMPTY
};
