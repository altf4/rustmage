pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledLandActivation(0)],
    }],
    activated: &[ActivatedAbility::tap(&[Instruction::create_tokens(
        Card(5302),
        1,
    )])],
    ..CardRules::EMPTY
};
