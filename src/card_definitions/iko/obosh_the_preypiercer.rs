const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleControlledOddManaValueDamage;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        companion: Some(CompanionCondition::OddNonlandManaValues),
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::Black, ChoiceColor::Red]),
            ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
