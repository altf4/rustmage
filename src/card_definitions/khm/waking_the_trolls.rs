pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(object(2)),
            program: &[Instruction::Destroy],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 2,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::ReturnTargets(ReturnSpec::YOUR_CONTROL)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(9302),
                amount: AmountValue::ControllerLandSurplusOverTarget,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
