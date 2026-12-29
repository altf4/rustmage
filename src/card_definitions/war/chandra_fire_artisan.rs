// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::exile_and_play_this_turn(7)],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLoyaltyCountersRemoved,
        targets: one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            TargetRule::PLANESWALKER,
        ])),
        program: &[Instruction::damage_amount(
            AmountValue::CounterRemovalAmount,
        )],
    }],
    ..CardRules::EMPTY
};
