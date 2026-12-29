const CONTROLLED: CountFilter = CountFilter::controlled(0);
const GOALS: StatValue = StatValue::Sum(&[
    StatValue::AtLeast {
        value: &StatValue::Colors(CONTROLLED),
        minimum: 5,
    },
    StatValue::AtLeast {
        value: &StatValue::CardTypesUnion(&[
            CONTROLLED,
            CountFilter {
                zone: CountZone::Graveyard,
                cards_only: true,
                ..CONTROLLED
            },
        ]),
        minimum: 6,
    },
    StatValue::ControllerLifeAboveStarting { minimum: 0 },
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::GainLife(PlayerSet::Each, AmountValue::Fixed(5)),
            Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1)),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_UPKEEP,
                guard: StepGuard::at_least(GOALS, 3),
            },
            &[Instruction::WinGame],
        ),
    ],
    ..CardRules::EMPTY
};
