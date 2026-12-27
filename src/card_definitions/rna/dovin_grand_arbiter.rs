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
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Loyalty,
            amount: 1,
        }],
    }],
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::ControlledCreatureCombatDamageAnyPlayer,
                ability: 0,
                once: false,
            }],
        ),
        loyalty(
            -1,
            TargetPlan::NONE,
            &[
                Instruction::CreateTokens {
                    token: Card(5266),
                    amount: 1,
                    tapped: false,
                },
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 10,
                    count: LibrarySelectionCount::Fixed(3),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(10),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            })],
        ),
    ],
    ..CardRules::EMPTY
};
