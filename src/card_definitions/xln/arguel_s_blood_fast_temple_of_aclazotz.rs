pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 2,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[Instruction::draw(1)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::ControllerLife, 5),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::may(1), Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};
