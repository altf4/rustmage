pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Fixed([0, 0, 4, 0, 0, 0]),
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
            subtype: "Swamp",
            ability: 0,
        }],
    }],
    ..CardRules::EMPTY
};
