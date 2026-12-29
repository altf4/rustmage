const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0; 6],
            generic: 0,
            alternatives: &[],
            additional: None,
            mana_component: false,
            tap: false,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: Some(change),
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 3, 0, 0])),
                Instruction::ExileTopChoosePlay {
                    amount: AmountValue::Fixed(3),
                    next_turn: false,
                },
            ],
        ),
        loyalty(
            1,
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::CreateCopyTokenWithExceptions {
                subject: Subject::Targets,
                amount: 1,
                exceptions: CopyExceptions::HASTE_AND_SACRIFICE,
            }],
        ),
        loyalty(
            -4,
            TargetPlan::up_to(8, TargetRule::CREATURE_OR_PLANESWALKER),
            &[Instruction::DamageDivided {
                total: AmountValue::Fixed(8),
                remember_creatures: false,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
