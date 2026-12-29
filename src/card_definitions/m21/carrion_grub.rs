const GRAVE_POWER: ScalingModifier =
    ScalingModifier::source(StatValue::GreatestCreatureCardPowerInGraveyard, 1, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(GRAVE_POWER)],
    }],
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Controller,
        4,
    )])],
    ..CardRules::EMPTY
};
