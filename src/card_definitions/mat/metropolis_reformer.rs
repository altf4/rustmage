pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayerHexproof],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::DamageReceivedAmount,
        )],
    )],
    ..CardRules::EMPTY
};
