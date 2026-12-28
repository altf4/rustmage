// Direct typed rules from the pinned Oracle and XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHandLinked,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::IfLinkedExileDistinctManaValues {
                minimum: 5,
                skip: 3,
            },
            Instruction::GainLife(PlayerSet::Controller, 5),
            Instruction::UntapSource,
            Instruction::TransformSource,
        ],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
