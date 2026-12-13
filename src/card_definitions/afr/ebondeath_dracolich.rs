pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    entry: EntryTapped::Always,
    effect: Effect::Creature(5, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfGraveyardCastIf(
            StatValue::CreatureNotNamedDiedThisTurn("Ebondeath, Dracolich"),
        )],
    }],
    ..CardRules::EMPTY
};
