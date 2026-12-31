pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CANT_BLOCK.union(Keywords::CANT_BE_BLOCKED),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfGraveyardCastIf(StatValue::Sum(
            &[
                StatValue::HasColor {
                    filter: CountFilter::controlled(0),
                    color: ChoiceColor::Black,
                },
                StatValue::HasColor {
                    filter: CountFilter::controlled(0),
                    color: ChoiceColor::Green,
                },
            ],
        ))],
    }],
    ..CardRules::EMPTY
};
