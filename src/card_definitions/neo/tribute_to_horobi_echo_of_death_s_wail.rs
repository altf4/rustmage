pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::CreateTokens {
                players: PlayerSet::Opponent,
                token: Card::from_catalogue_id(7495),
                amount: AmountValue::Fixed(1),
                tapped: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::CreateTokens {
                players: PlayerSet::Opponent,
                token: Card::from_catalogue_id(7495),
                amount: AmountValue::Fixed(1),
                tapped: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: false,
            }],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
