// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(2),
            },
        ],
    }],
    ..CardRules::EMPTY
};
