const TAP: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Gate"),
                    ..CountFilter::controlled(0)
                }),
                2,
            ),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    }],
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 0, 1,
            ]))],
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
