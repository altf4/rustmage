pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::damage_players(PlayerSet::Opponent, 2),
                Instruction::gain_life(2),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::damage_players(PlayerSet::Opponent, 2),
                Instruction::gain_life(2),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::CreateSizedTokenThenDamageController {
                token: Card::from_catalogue_id(12120),
                size: AmountValue::Stat(StatValue::ControllerHalfLifeRoundedUp),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
