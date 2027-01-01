pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule::ENCHANTED_PERMANENT_DIES,
            &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnEventCard(ReturnSpec::OWNER),
                Instruction::ScheduleNextEndStepWithEntryAndDepartedSource { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedSourceAttachedToEntry],
        ),
    ],
    ..CardRules::EMPTY
};
