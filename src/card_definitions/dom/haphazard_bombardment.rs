pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(ENCHANTMENT_KIND),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(4),
                optional_skip: None,
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::Aim,
                amount: AmountValue::Fixed(1),
            },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(
                    StatValue::OpposingPermanentsWithCounter(CounterKind::Aim),
                    2,
                ),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::DestroyRandomOpposingPermanentWithCounter(
                CounterKind::Aim,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
