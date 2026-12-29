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
            Instruction::draw(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHandLinked,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::IfLinkedExileDistinctManaValues {
                minimum: 5,
                skip: 3,
            },
            Instruction::gain_life(5),
            Instruction::Untap(Subject::Source),
            Instruction::TransformSource,
        ],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
