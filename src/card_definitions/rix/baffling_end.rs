pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: 3,
            }),
            program: &[Instruction::Exile],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Targeted,
                token: Card::from_catalogue_id(12307),
                amount: AmountValue::Fixed(1),
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
