pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent sacrifices a creature or planeswalker with greatest mana value",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeGreatestManaValue,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    kinds: 1 | 64,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        },
        SpellMode {
            text: "Exile your top three cards and play them until your next end step",
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileTopPlayUntilNextEndStep(3)],
        },
        SpellMode {
            text: "Exile target player's graveyard",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
        },
    ]),
    ..CardRules::EMPTY
};
