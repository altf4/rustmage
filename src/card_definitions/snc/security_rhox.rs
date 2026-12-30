const ALTERNATIVE: ManaCost = ManaCost::with_symbols(0, &[ChoiceColor::Red, ChoiceColor::Green]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfTreasureManaAlternative(
            ALTERNATIVE,
        )],
    }],
    ..CardRules::EMPTY
};
