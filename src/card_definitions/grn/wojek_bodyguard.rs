pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::MENTOR],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CantAttackAlone,
            StaticAbilityFragment::CantBlockAlone,
        ],
    }],
    ..CardRules::EMPTY
};
