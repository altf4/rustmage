pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::LoyaltyPlaneswalkerCreature],
    }],
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    ..CardRules::EMPTY
};
