// Authored from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                colored: [0; 6],
                generic: 0,
                alternatives: &[],
                additional: None,
                mana_component: false,
                tap: true,
                sacrifice: false,
                exile_self: false,
                discard: false,
                life: 0,
                remove: Some((Some(CounterKind::Net), 1)),
                loyalty: None,
            },
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: true,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::Tap,
                Instruction::PreventTargetActivationsWhileTapped,
            ],
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 1,
                alternatives: &[],
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileControlledOrGraveyard,
                    filter: SacrificeFilter {
                        kinds: 16,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                }),
                mana_component: true,
                tap: false,
                sacrifice: false,
                exile_self: true,
                discard: false,
                life: 0,
                remove: None,
                loyalty: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnCraftedSourceTransformed],
            sorcery: true,
            once_per_turn: false,
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        fixed_entry_counters: &[(CounterKind::Net, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
