pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(10915),
                amount: 2,
                tapped: false,
            },
            Instruction::BoostControlledPermanents {
                filter: ControlledPermanentFilter {
                    subtype: Some("Elemental"),
                    ..ControlledPermanentFilter::ANY
                },
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::HASTE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
