// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PayPlayerCountersOrSkip {
                cost: PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 2,
                },
                skip: 1,
            },
            Instruction::Skip(2),
            Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};
