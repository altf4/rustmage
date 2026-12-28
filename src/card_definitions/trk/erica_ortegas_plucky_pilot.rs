// Oracle and official Star Trek release notes; pinned XMage class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesTapped,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::MayPutHandLand {
                    tapped: false,
                    skip: 0,
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::CapturedEntryResultCount,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::ScheduleStep {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    ability: 1,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseControlledPermanentToHand(
                SacrificeFilter::LAND,
            )],
        },
    ],
    ..CardRules::EMPTY
};
