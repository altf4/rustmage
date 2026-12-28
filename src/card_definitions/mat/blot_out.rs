pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileGreatestManaValue,
            players: PlayerSet::Targeted,
            filter: SacrificeFilter {
                kinds: 1 | 64,
                ..SacrificeFilter::ANY
            },
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
