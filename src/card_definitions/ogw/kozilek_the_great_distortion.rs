pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(12, 12),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::ControllerHandSize, 6),
            event: &TriggerCondition::SelfCast,
        },
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::ControllerHandDeficit(7),
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardManaValue { value: None },
                ..AdditionalCost::DISCARD
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::SPELL,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::ActivationNonmanaX, Instruction::Counter],
    )],
    ..CardRules::EMPTY
};
