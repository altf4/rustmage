// Direct typed behavior from the pinned Oracle and XMage sources.
const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::exile_and_play_this_turn(7)],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLoyaltyCountersRemoved,
        targets: one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: true,
            },
            object(PLANESWALKER_KIND as u8),
        ])),
        program: &[Instruction::Damage(AmountValue::CounterRemovalAmount)],
    }],
    ..CardRules::EMPTY
};
