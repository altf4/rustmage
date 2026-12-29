pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::LAND),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::graveyard(LAND_KIND, TargetRelation::Any)),
            program: &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::OPPONENT),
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
