pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Creatures you control get +2/+1 until end of turn.",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                2,
                1,
            )],
        ),
        SpellMode {
            text: "Destroy target artifact or enchantment. You gain 2 life.",
            targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY, Instruction::gain_life(2)],
        },
    ]),
    ..CardRules::EMPTY
};
