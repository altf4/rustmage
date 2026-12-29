pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(generic(3))
                },
                &[Instruction::ToggleDayNight],
            )
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DayNightChanged,
        &[
            Instruction::gain_life(1),
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};
