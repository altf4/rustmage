// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::LAND,
                amount: 2,
                optional_skip: None,
            },
            Instruction::search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 4,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: true,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
