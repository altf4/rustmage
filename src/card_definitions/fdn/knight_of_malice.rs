// Direct typed behavior; complete Oracle and pinned executable sources reviewed.
const CONDITION: StatValue = StatValue::HasColor {
    filter: CountFilter::battlefield(CastRelation::Any, 0),
    color: ChoiceColor::White,
};
const BONUS: ScalingModifier = ScalingModifier::source(CONDITION, 1, 0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::QualifiedHexproof(
                SourceCharacteristicFilter::Color(ChoiceColor::White),
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
        },
    ],
    ..CardRules::EMPTY
};
