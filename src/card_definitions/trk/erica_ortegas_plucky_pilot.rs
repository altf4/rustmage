// Oracle and official Star Trek release notes; pinned XMage class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesTapped,
            &[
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
                Instruction::schedule_next(TriggerStep::End, 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::return_controlled(SacrificeFilter::LAND, None)],
        ),
    ],
    ..CardRules::EMPTY
};
