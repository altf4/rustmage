pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SubtypeActivation {
            subtype: "Sliver",
            creatures_only: true,
            controlled_only: false,
            condition: StatValue::Fixed(1),
            ability: 0,
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    ..CardRules::EMPTY
};
