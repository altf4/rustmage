const fn own_nonland_graveyard(kinds: u8) -> TargetRule {
    TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds,
        relation: 0,
        other: false,
        nonland: true,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}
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
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 16 | 1,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: 1,
            }),
            program: &[
                Instruction::Tap,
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
                base: &TargetRule::Union(&[
                    own_nonland_graveyard(1 | 16 | 32 | 64),
                    TargetRule::Filtered {
                        base: &own_nonland_graveyard(0),
                        predicate: &TargetPredicate::Kinds(256),
                    },
                ]),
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
            program: &[Instruction::CreateTokens {
                token: Card(7506),
                amount: 1,
                tapped: false,
            }],
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        phyrexian_spell_symbols: &[PhyrexianSymbol::Hybrid {
            primary: ChoiceColor::Green,
            secondary: ChoiceColor::Blue,
        }],
        replacement_effects: &[ReplacementSpec::Compleated],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
