const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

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
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..TAP
        },
        ActivatedAbility {
            program: &[Instruction::AddMana(
                ManaProduction::ControlledLandManaTypes {
                    gates_only: true,
                    with_plus_one: None,
                },
            )],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
