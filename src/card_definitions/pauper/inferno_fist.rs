pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    aura: Some(AuraSpec::YOUR_CREATURE),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
        one(TargetRule::Any),
        &[Instruction::damage(2)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
    }],

    ..CardRules::EMPTY
};
