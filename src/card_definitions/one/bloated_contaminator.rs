pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
    }],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
