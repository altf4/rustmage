const BEAR_BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(2),
    own_turn: true,
    condition: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceControllerTurnCreatureTypes(&["Bear"]),
            StaticAbilityFragment::BaseStatSetter(BEAR_BASE),
        ],
    }],
    ..CardRules::EMPTY
};
