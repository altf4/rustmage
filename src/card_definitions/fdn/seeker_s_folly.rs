pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent discards two cards.",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
        SpellMode::untargeted(
            "Creatures your opponents control get -1/-1 until end of turn.",
            &[Instruction::grow_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                -1,
                -1,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
