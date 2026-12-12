pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::DamageForExcess(AmountValue::Fixed(7)),
            Instruction::IfNoExcessDamage { skip: 2 },
            Instruction::RememberExcessDamage,
            Instruction::ReflexiveWithTargetLimit {
                ability: 0,
                limit: AmountValue::MovedCount,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16 | 32,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            amount: AmountValue::ReflexiveTargetLimit,
            maximum: None,
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
