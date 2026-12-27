const HALF_X: AmountValue = AmountValue::Divided {
    value: &AmountValue::ChosenX,
    divisor: printed_nonzero!(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        x_symbols: 1,
        x_entry_counters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GainLifeScaled(PlayerSet::Controller, HALF_X),
            Instruction::DrawScaled(PlayerSet::Controller, HALF_X),
        ],
    }],
    ..CardRules::EMPTY
};
