const LAND: SacrificeFilter = SacrificeFilter::LAND;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                filter: LAND,
                amount: 1,
                optional_skip: None,
            },
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 2, true)),
        ],
    ),
    ..CardRules::EMPTY
};
