pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent sacrifices a creature or planeswalker with greatest mana value",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeGreatestManaValue,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        },
        SpellMode::untargeted(
            "Exile your top three cards and play them until your next end step",
            &[Instruction::ExileTopPlayUntilNextEndStep(3)],
        ),
        SpellMode {
            text: "Exile target player's graveyard",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
        },
    ]),
    ..CardRules::EMPTY
};
