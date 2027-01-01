pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black],
                ))],
                4,
            ),
            Instruction::CaptureEntryResult,
            Instruction::ReturnRandomGraveyardCreature {
                exile_on_exit: true,
            },
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::FLYING
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::HASTE),
                permanent: true,
            },
            Instruction::ScheduleEntryResultExile { own_end_step: true },
        ],
    )],
    ..CardRules::EMPTY
};
