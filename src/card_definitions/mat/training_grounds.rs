pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledActivationReduction {
            kinds: CREATURE_KIND,
            amount: ActivationReductionAmount::Fixed(2),
            leave_one_mana: true,
        }],
    }],
    ..CardRules::EMPTY
};
