pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileCreatureAndGraveyard,
            players: PlayerSet::Targeted,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
