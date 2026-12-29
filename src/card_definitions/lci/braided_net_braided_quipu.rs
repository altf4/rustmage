// Authored from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::Net), 1)),
                ..ActivationCost::TAP
            },
            one(TargetRule::Object(ObjectTarget {
                other: true,
                nonland: true,
                ..ObjectTarget::ANY
            })),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventTargetActivationsWhileTapped,
            ],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::ExileControlledOrGraveyard,
                        filter: SacrificeFilter {
                            kinds: ARTIFACT_KIND,
                            ..SacrificeFilter::OTHER_CREATURE
                        },
                    }),
                    exile_self: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
                },
                &[Instruction::ReturnCraftedSourceTransformed],
            )
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        fixed_entry_counters: &[(CounterKind::Net, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
