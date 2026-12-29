pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Multiple {
                value: &AmountValue::KickerCount,
                factor: 3,
            },
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
            &[
                Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
                Instruction::RevealTopToHandLoseManaValue(PlayerSet::Controller),
            ],
        ),
    ],
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost::with_symbols(0, &[ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::White]),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
