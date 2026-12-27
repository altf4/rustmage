pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Search(SearchSpec {
            filter: SearchFilter::AllOf(&[
                SearchFilter::Subtype("Mercenary"),
                SearchFilter::KindsManaValue {
                    kinds: 1 | 2 | 16 | 32 | 64 | 256,
                    minimum: 0,
                    maximum: 2,
                },
            ]),
            maximum: 1,
            destination: SearchDestination::Battlefield,
            tapped: false,
            reveal: false,
        })],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
