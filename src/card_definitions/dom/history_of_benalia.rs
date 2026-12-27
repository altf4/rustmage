const KNIGHT: &[Instruction] = &[Instruction::CreateTokens {
    token: Card(5259),
    amount: 1,
    tapped: false,
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: KNIGHT,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: KNIGHT,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::BoostControlledPermanents {
                filter: ControlledPermanentFilter {
                    subtype: Some("Knight"),
                    ..ControlledPermanentFilter::ANY
                },
                stats: Stats {
                    power: 2,
                    toughness: 1,
                },
                keywords: Keywords::NONE,
            }],
        },
    ],
    ..CardRules::EMPTY
};
