// Directly authored from the paired complete Oracle and pinned XMage sources.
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
                remove: None,
                loyalty: None,
            },
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::CreateTokenChoice(&[
                Card(5346),
                Card(5296),
                Card(5246),
            ])],
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                colored: [0; 6],
                generic: 3,
                alternatives: &[],
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificeDifferentNames(3),
                    filter: SacrificeFilter {
                        tokens: Some(true),
                        ..SacrificeFilter::ARTIFACT
                    },
                }),
                mana_component: true,
                tap: true,
                sacrifice: false,
                exile_self: false,
                discard: false,
                life: 0,
                remove: None,
                loyalty: None,
            },
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Artifact,
                1,
                false,
            ))],
            sorcery: true,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
