pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Damage creatures, planeswalkers, and battles",
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Each,
                    kinds: CREATURE_KIND | PLANESWALKER_KIND | BATTLE_KIND,
                },
                AmountValue::Fixed(2),
            )],
        },
        SpellMode {
            text: "Put cards from hand on bottom and draw",
            targets: TargetPlan::NONE,
            program: &[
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
        },
    ]),
    ..CardRules::EMPTY
};
