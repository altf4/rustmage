pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Any),
            program: &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(3),
            }],
        },
        TriggeredAbility::EVOKE_SACRIFICE,
    ],
    extras: &CardExtras::evoke(&[ManaCost::WHITE]),
    ..CardRules::EMPTY
};
