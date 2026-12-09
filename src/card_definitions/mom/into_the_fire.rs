pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Damage creatures, planeswalkers, and battles",
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayerPermanents {
                players: PlayerSet::Each,
                kinds: 1 | 64 | 256,
                amount: AmountValue::Fixed(2),
            }],
        },
        SpellMode {
            text: "Put cards from hand on bottom and draw",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::BottomHandRememberCount,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 0,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 0,
                    optional_skip: None,
                },
                Instruction::DrawScaled(
                    PlayerSet::Controller,
                    AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
                ),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
