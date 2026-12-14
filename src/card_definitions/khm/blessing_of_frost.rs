pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DistributeCountersAmongPermanentsScaled {
                total: AmountValue::SnowManaSpent,
                kind: CounterKind::PlusOne,
                filter: BattlefieldFilter {
                    kinds: 1,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                },
                allow_zero: true,
            },
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::ControlledCreaturePowerCount { minimum: 4 },
            ),
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
