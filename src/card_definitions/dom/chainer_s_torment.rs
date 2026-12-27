pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DamagePlayers(PlayerSet::Opponent, 2),
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DamagePlayers(PlayerSet::Opponent, 2),
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateSizedTokenThenDamageController {
                token: Card::from_catalogue_id(12120),
                size: AmountValue::Stat(StatValue::ControllerHalfLifeRoundedUp),
            }],
        },
    ],
    ..CardRules::EMPTY
};
