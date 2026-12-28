pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ATTACHED_CANT_ATTACK_OR_BLOCK],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentCreatureMana(
                ManaProduction::any_color(1),
            )],
        },
    ],

    ..CardRules::EMPTY
};
