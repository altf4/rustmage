const BONUS: ScalingModifier = ScalingModifier::source(StatValue::CyclingCardsInGraveyard, 1, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
