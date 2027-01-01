pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    aura: Some(AuraSpec::YOUR_CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToPlayer,
        targets: one(TargetRule::ENCHANTMENT),
        program: &[
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::DESTROY,
        ],
    }],
    ..CardRules::EMPTY
};
