use crate::engine::Zone;

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::PutHandCreatureAttacking {
                    maximum: AmountValue::Fixed(u16::MAX),
                },
                Instruction::ScheduleStepWithEntryResult {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    ability: 2,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard, Zone::Exile],
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_if(OptionalCondition::DepartedSourceInGraveyardOrExile, 1),
                Instruction::PutDepartedSourceNthFromTop(3),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        },
    ],
    ..CardRules::EMPTY
};
