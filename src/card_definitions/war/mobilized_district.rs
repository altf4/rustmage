const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        activation_generic_reductions: &[(
            1,
            ActivationGenericReduction::Stat {
                value: StatValue::LegendaryCreaturesOrPlaneswalkersYouControl,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AnimateSource(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Citizen"]),
                base: Some((3, 3)),
                keywords: Keywords::VIGILANCE,
                duration: AnimationDuration::EndOfTurn,
            })],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
