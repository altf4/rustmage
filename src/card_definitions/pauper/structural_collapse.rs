pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::ARTIFACT,
                amount: 1,
                optional_skip: None,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::LAND,
                amount: 1,
                optional_skip: None,
            },
            Instruction::damage(2),
        ],
    ),
    ..CardRules::EMPTY
};
