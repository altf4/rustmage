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
            &[Instruction::ExileTopPlay {
                amount: 1,
                next_turn: false,
            }],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::ExileTopPlay {
                amount: 7,
                next_turn: false,
            }],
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
        program: &[Instruction::DamageScaled(AmountValue::CounterRemovalAmount)],
    }],
    ..CardRules::EMPTY
};
