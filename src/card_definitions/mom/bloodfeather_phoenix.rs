// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    mana: ManaCost {
                        colored: [0, 0, 0, 1, 0, 0],
                        generic: 0,
                    },
                    ..ResolutionCost::FREE
                }],
                skip: 3,
            },
            Instruction::CaptureEntryResult,
            Instruction::ReturnSourceToBattlefield { tapped: false },
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
