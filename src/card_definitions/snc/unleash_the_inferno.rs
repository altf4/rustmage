pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::DamageForExcess(AmountValue::Fixed(7)),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ExcessDamage,
                minimum: 1,
                skip: 1,
            },
            Instruction::ReflexiveWithTargetLimit {
                ability: 0,
                limit: AmountValue::ExcessDamage,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::opposing_permanent(ARTIFACT_KIND | ENCHANTMENT_KIND),
            amount: AmountValue::ReflexiveTargetLimit,
            maximum: None,
        }),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
