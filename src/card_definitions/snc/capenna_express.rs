const ANIMATE: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost {
        additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
            subtype: Some("Treasure"),
            ..SacrificeFilter::ANY
        })),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AnimateSource(AnimationSpec {
        artifact: true,
        creature_types: AnimationCreatureTypes::Unchanged,
        base: None,
        keywords: Keywords::NONE,
        duration: AnimationDuration::EndOfTurn,
    })],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ANIMATE,
        ActivatedAbility {
            cost: ActivationCost::ZERO,
            program: &[Instruction::Crew { minimum: 3 }],
            ..ANIMATE
        },
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 6,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
