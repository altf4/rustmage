pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            cycling: true,
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: true,
                discard: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Search(SearchSpec {
                filter: SearchFilter::Subtype("Forest"),
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            })],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 3, 0,
            ]))],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
