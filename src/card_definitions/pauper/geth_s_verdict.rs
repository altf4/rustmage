pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: 1,
                optional_skip: None,
            },
            Instruction::LoseLife(PlayerSet::Targeted, 1),
        ],
    ),
    ..CardRules::EMPTY
};
