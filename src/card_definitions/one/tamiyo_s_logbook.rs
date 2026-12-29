const OTHER_ARTIFACTS: StatValue = StatValue::Count(CountFilter {
    other: true,
    ..CountFilter::controlled(ARTIFACT_KIND)
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue]))
        },
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: OTHER_ARTIFACTS,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
