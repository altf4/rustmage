// Direct typed rules from the pinned Oracle and XMage sources.
const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControllerDamageToEnchantedCreature;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    aura: Some(AuraSpec::YOUR_CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::from_recipient(StatValue::SourceAuraOrEquipmentCount, 2, 2),
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
        },
    ],
    ..CardRules::EMPTY
};
