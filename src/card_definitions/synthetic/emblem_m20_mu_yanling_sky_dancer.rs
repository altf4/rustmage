pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    activated: &[ActivatedAbility::tap(&[Instruction::draw(1)])],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
            subtype: "Island",
            ability: 0,
        }],
    }],
    ..CardRules::EMPTY
};
