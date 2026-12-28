const MANA: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::any_color(1))],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..MANA
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::TapPermanents(1),
                        any: &[CostMatch::Legendary],
                    },
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            ..MANA
        },
    ],
    ..CardRules::EMPTY
};
