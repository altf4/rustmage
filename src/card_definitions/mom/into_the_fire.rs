pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Damage creatures, planeswalkers, and battles",
            &[Instruction::damage_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Each,
                    kinds: CREATURE_KIND | PLANESWALKER_KIND | BATTLE_KIND,
                },
                AmountValue::Fixed(2),
            )],
        ),
        SpellMode::untargeted(
            "Put cards from hand on bottom and draw",
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::BottomHandRememberCount,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
                Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
                ),
            ],
        ),
    ]),
    ..CardRules::EMPTY
};
