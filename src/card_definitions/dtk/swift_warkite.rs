pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::CaptureEntryResult,
            Instruction::MayDeployFromHandOrGraveyardAtMost {
                filter: SearchFilter::Creature,
                maximum_mana_value: AmountValue::Fixed(3),
                counters: (CounterKind::PlusOne, 0),
            },
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: true,
            },
            Instruction::ScheduleStepWithEntryResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 1,
            },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        ),
    ],
    ..CardRules::EMPTY
};
