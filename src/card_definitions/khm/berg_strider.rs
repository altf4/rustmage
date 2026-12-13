pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 16,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::Tap,
            Instruction::IfAmountAtLeast {
                value: AmountValue::SnowManaSpent,
                minimum: 1,
                skip: 1,
            },
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
