const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::GainLife(PlayerSet::Controller, 3)],
        ),
        loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::PutControlledPermanentCounterBatchWithOthers {
                all: &[(
                    ControlledPermanentFilter {
                        all_kinds: 1,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::PlusOne,
                    1,
                )],
                other: &[(
                    ControlledPermanentFilter {
                        all_kinds: 64,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::Loyalty,
                    1,
                )],
            }],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentKeywords {
            kinds: 1,
            other: false,
            keywords: Keywords::VIGILANCE,
        }],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
