pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 1, 0, 3, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 2, 0, 2, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 3, 0, 1, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 4, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::LifeGained {
                first_only: true,
                own_turn: false,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    }],
    ..CardRules::EMPTY
};
