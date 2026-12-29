pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ReturnEventCardToHand,
    ])],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ATTACHED_CANT_BLOCK],
        },
    ],

    ..CardRules::EMPTY
};
