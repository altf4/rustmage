// Direct typed rules from the pinned Oracle and XMage sources.
const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets,
        program,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            )],
        ),
        loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(12307),
                1,
            )],
        ),
        loyalty(
            0,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: usize::MAX,
            }),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::DamageDivided {
                    total: AmountValue::ChosenX,
                    remember_creatures: true,
                },
                Instruction::PreventDamagedCreaturesBlockingThisTurn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
