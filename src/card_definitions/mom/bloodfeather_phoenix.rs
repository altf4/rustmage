// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle,
        },
        &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    mana: ManaCost::with_symbols(0, &[ChoiceColor::Red]),
                    ..ResolutionCost::FREE
                }],
                skip: 3,
            },
            Instruction::CaptureEntryResult,
            Instruction::ReturnSource(ReturnSpec::OWNER),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: false,
            },
        ],
    )],
    ..CardRules::EMPTY
};
