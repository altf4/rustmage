pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(4)],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::OpponentDiscardToBattlefield),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
