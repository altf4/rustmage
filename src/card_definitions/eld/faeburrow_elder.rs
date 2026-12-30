const COLORS: ScalingModifier =
    ScalingModifier::source(StatValue::Colors(CountFilter::controlled(0)), 1, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(COLORS)],
    }],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ColorsAmongControlledPermanents,
    )])],
    ..CardRules::EMPTY
};
