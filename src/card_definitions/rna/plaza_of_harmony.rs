pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Gate"),
                    ..CountFilter::controlled(0)
                }),
                2,
            ),
        },
        &[Instruction::gain_life(3)],
    )],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(
            ManaProduction::ControlledLandManaTypes {
                gates_only: true,
                with_plus_one: None,
            },
        )]),
    ],
    ..CardRules::EMPTY
};
