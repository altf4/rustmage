const fn loyalty(amount: i32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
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
            2,
            &[
                Instruction::may_sacrifice_remembering(
                    SacrificeFilter::CREATURE,
                    SacrificeValue::ManaValue,
                    1,
                ),
                Instruction::SearchSacrificedManaValue {
                    kinds: CREATURE_KIND,
                    increment: 1,
                },
            ],
        ),
        loyalty(
            1,
            &[
                Instruction::mill(PlayerSet::Controller, 5),
                Instruction::SelectMilled(MilledSelectionSpec {
                    filter: MilledFilter::Kinds(CREATURE_KIND),
                    count: MilledCount::Range {
                        minimum: 0,
                        maximum: 5,
                    },
                    destination: MilledDestination::Hand,
                }),
            ],
        ),
        loyalty(-1, &[Instruction::create_tokens(Card(7239), 1)]),
    ],
    ..CardRules::EMPTY
};
