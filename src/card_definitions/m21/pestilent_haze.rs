pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Shrink creatures",
            &[Instruction::grow_group(BattlefieldGroup::CREATURES, -2, -2)],
        ),
        SpellMode::untargeted(
            "Remove loyalty",
            &[Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Each,
                    kinds: PLANESWALKER_KIND,
                },
                BattlefieldGroupEffect::RemoveCounters {
                    kind: CounterKind::Loyalty,
                    amount: 2,
                },
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
