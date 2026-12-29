// Directly authored from the pinned Oracle and XMage implementation.
const INCREASE: ReplacementSpec =
    ReplacementSpec::ControlledNoncreatureDamageToCreatureBattleOrOpponentPlus(2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    deck_limit: None,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, INCREASE)],
    }],
    triggers: &[TriggeredAbility::PROWESS],
    ..CardRules::EMPTY
};
