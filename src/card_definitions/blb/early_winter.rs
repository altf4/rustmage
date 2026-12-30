pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Target opponent exiles an enchantment they control.",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileControlled,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
