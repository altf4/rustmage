pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::up_to(
            1,
            TargetRule::in_your_graveyard(CREATURE_KIND | ARTIFACT_KIND),
        ),
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: true,
            },
            Instruction::ScheduleEntryResultExile {
                own_end_step: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
