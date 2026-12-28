pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileControlled,
                players: PlayerSet::Targeted,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
                filter: SacrificeFilter::CREATURE,
            }],
        },
        SpellMode {
            text: "Reveal hand and exile a nonland card",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::RevealTargetHandExileNonland],
        },
    ]),
    ..CardRules::EMPTY
};
