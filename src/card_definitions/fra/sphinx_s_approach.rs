// Complete Oracle and pinned XMage rules; admission is conditional on candidate validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileSourceAndNamed {
                    name: "Sphinx's Approach",
                    amount: 4,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: 4,
                optional_skip: Some(1),
            },
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::Subtype("Sphinx")]),
                1,
                false,
            )),
        ],
    ),
    deck_limit: None,
    ..CardRules::EMPTY
};
