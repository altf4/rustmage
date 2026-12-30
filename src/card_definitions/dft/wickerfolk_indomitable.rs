// Complete Oracle/XMage: this permission is a separately announced ordinary-mana route.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
            life: 2,
            additional: AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT_OR_CREATURE),
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
