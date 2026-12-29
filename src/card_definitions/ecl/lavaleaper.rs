// All creatures have haste; mana event facts are captured before costs depart.
const HASTE: KeywordGrant = KeywordGrant::matching(CreatureFilter::ANY, Keywords::HASTE);
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(HASTE)],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::BasicLandTapManaBonus(1)],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
