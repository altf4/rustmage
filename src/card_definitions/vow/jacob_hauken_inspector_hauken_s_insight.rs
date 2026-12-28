pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHandLinkedFaceDownLook,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 4,
                    colored: [0, 2, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::TransformSource,
        ],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
