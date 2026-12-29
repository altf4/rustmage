pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Compleated,
        )],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventNextControllerUntap(Subject::Targets),
            ],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::ManaValueExactly {
                base: &TargetRule::Object(ObjectTarget {
                    kinds: PERMANENT_KINDS,
                    nonland: true,
                    ..ObjectTarget::YOUR_GRAVEYARD
                }),
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::ExileAndCopyGraveyardCard,
            ],
            guard: ActivationGuard::Always,
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(7506), 1)],
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        phyrexian_spell_symbols: &[PhyrexianSymbol::Hybrid {
            primary: ChoiceColor::Green,
            secondary: ChoiceColor::Blue,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
