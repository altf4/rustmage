use crate::engine::Zone;

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::CaptureEntryResult,
            Instruction::PutHandCreatureAttacking {
                maximum: AmountValue::Fixed(u16::MAX),
            },
            Instruction::ScheduleStepWithEntryResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 2,
            },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard, Zone::Exile],
                ..DepartureRule::ANY
            }),
            &[
                Instruction::may_if(OptionalCondition::DepartedSourceInGraveyardOrExile, 1),
                Instruction::PutDepartedSourceNthFromTop(3),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        ),
    ],
    ..CardRules::EMPTY
};
