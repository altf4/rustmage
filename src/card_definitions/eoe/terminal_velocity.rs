// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CaptureEntryResult,
            Instruction::PutHandFiltered {
                filter: SearchFilter::Kinds(CREATURE_KIND | ARTIFACT_KIND),
                skip: 2,
            },
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: true,
            },
            Instruction::GrantEntryResultTriggers(&[0, 1]),
        ],
    ),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfLeaves),
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES,
                AmountValue::DepartureManaValue,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::YOUR_END_STEP),
            &[Instruction::SacrificeSource],
        ),
    ],
    ..CardRules::EMPTY
};
