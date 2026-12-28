pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 1 | 64,
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::AddPoison(PlayerSet::Opponent, 1),
        ],
    ),
    ..CardRules::EMPTY
};
