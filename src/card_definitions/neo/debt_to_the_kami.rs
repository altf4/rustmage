pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a creature",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileControlled,
                players: PlayerSet::Targeted,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
                filter: SacrificeFilter::CREATURE,
            }],
        },
        SpellMode {
            text: "Exile a controlled enchantment",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileControlled,
                players: PlayerSet::Targeted,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
                filter: SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                },
            }],
        },
    ]),
    ..CardRules::EMPTY
};
