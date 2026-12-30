// Direct typed back face from the paired Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::Count(CountFilter::controlled(0)), 10),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
                &[Instruction::TransformSource],
            )
        },
    ],
    ..CardRules::EMPTY
};
