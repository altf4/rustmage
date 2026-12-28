pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            tap: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureSearchResult,
            Instruction::SearchCreatureWithMoreColorsThanSacrificed(SearchSpec {
                filter: SearchFilter::Creature,
                maximum: 1,
                destination: SearchDestination::Exile,
                tapped: false,
                reveal: false,
            }),
            Instruction::CastExiledSearchResultPaid,
        ],
    }],
    ..CardRules::EMPTY
};
