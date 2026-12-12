const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        sorcery: true,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
            &[Instruction::ChooseTargetCounterKindToPut(
                &CounterPlacementChoice {
                    options: &[
                        CounterKind::Flying,
                        CounterKind::FirstStrike,
                        CounterKind::Lifelink,
                        CounterKind::Vigilance,
                    ],
                    fixed: &[(CounterKind::PlusOne, 1)],
                },
            )],
        ),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 7,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AllOf(&[
                        LibrarySelectionFilter::Permanent,
                        LibrarySelectionFilter::ManaValueAtMost(3),
                    ]),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(7),
                destination: LibraryPickDestination::BattlefieldWithCounters(&[(
                    CounterKind::Shield,
                    1,
                )]),
                public: false,
                maximum_mana_value: None,
            })],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5313),
                amount: 5,
                tapped: false,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
