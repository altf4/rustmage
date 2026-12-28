pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: 1,
                optional_skip: None,
            },
            Instruction::create_tokens(Card(5531), 1),
        ],
    ),
    ..CardRules::EMPTY
};
