pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Enchantment,
                ordinal: None,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::InterveningIf {
                    guard: StepGuard::OwnedPermanentTypePutIntoGraveyardThisTurn(32),
                    event: &TriggerCondition::EACH_END_STEP,
                },
            },
            &[
                Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Graveyard), 1),
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
