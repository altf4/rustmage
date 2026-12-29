const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            exhaust: false,
            guard: ActivationGuard::Always,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
            targets: TargetPlan::NONE,
            cost: ActivationCost {
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter {
                        kinds: CREATURE_KIND | ARTIFACT_KIND,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                discard: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::OwnerLibrary],
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
