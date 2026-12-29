pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Blue])],
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
        },
        &[Instruction::surveil(1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::GRAVEYARD_CARDS,
                    minimum: 7,
                },
                3,
                0,
            ),
        )],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
