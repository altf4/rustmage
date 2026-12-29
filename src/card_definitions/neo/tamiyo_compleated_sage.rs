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
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_CREATURE),
                &[
                    Instruction::Tap(Subject::Targets),
                    Instruction::PreventNextControllerUntap(Subject::Targets),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(0),
                one(TargetRule::ManaValueExactly {
                    base: &TargetRule::Object(ObjectTarget {
                        kinds: PERMANENT_KINDS,
                        nonland: true,
                        ..ObjectTarget::YOUR_GRAVEYARD
                    }),
                    amount: AmountValue::ChosenX,
                    value: None,
                }),
                &[
                    Instruction::SourceCounterCost {
                        kind: CounterKind::Loyalty,
                    },
                    Instruction::ExileAndCopyGraveyardCard,
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-7),
                &[Instruction::create_tokens(Card(7506), 1)],
            )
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
