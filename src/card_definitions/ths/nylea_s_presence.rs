pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedLandAllBasicTypes],
    }],
    ..CardRules::EMPTY
};
