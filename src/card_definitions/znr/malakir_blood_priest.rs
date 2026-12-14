pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::PartySize)),
            Instruction::LoseLifeScaled(PlayerSet::Opponent, AmountValue::MovedCount),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    }],
    ..CardRules::EMPTY
};
