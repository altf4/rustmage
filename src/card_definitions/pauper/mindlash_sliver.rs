pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SubtypeActivation {
            subtype: "Sliver",
            creatures_only: false,
            controlled_only: false,
            condition: StatValue::Fixed(1),
            ability: 0,
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::discard_from(
            PlayerSet::Each,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
