// Authored from pinned Oracle and complete XMage source; awaiting rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 64,
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Kinds(64),
                1,
                false,
            )),
        ],
    ),
    ..CardRules::EMPTY
};
