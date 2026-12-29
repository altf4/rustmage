pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Pray for Protection — Creatures you control gain indestructible until end of turn.",
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::INDESTRUCTIBLE,
            )],
        ),
        SpellMode {
            text: "Strike a Deal — You and target opponent each draw two cards.",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(2))],
        },
    ]),
    ..CardRules::EMPTY
};
