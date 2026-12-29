pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(1),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
            ))],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter::controlled(1)),
                    minimum: Some(4),
                    maximum: None,
                },
                event: &TriggerCondition::YOUR_END_STEP,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::TransformSource],
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
