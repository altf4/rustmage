pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeColorsAndCount(colors::GREEN | colors::WHITE),
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::if_any_counted(1),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),

    ..CardRules::EMPTY
};
