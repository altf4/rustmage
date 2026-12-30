pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(9597),
            amount: AmountValue::Stat(StatValue::PartySize),
            tapped: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::PartySize, 4),
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::INDESTRUCTIBLE,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
