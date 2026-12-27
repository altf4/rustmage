pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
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
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::BasicLand,
                    SearchFilter::AnyOf(&[
                        SearchFilter::Subtype("Mountain"),
                        SearchFilter::Subtype("Forest"),
                        SearchFilter::Subtype("Plains"),
                    ]),
                ]),
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: false,
            })],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
