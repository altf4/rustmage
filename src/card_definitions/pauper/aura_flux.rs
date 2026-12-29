pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::YOUR_UPKEEP),
        &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::SacrificeSource,
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::OtherEnchantmentStepTrigger(0)],
    }],
    ..CardRules::EMPTY
};
