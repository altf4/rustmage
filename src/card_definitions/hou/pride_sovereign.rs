// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::Count(CountFilter {
                    subtype: Some("Cat"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                1,
                1,
            ),
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        &[
            Instruction::ExertCost,
            Instruction::create_tokens(Card(5252), 2),
        ],
    )],
    ..CardRules::EMPTY
};
