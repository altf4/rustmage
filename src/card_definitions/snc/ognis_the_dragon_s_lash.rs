pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksWithKeyword(Keywords::HASTE),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5302),
            amount: 1,
            tapped: true,
        }],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 1,
                colored: [0, 0, 1, 2, 0, 0],
            },
            ManaCost {
                generic: 1,
                colored: [0, 0, 1, 1, 1, 0],
            },
            ManaCost {
                generic: 1,
                colored: [0, 0, 0, 3, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
