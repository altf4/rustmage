pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Creatures you control get +3/+3 until end of turn.",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                3,
                3,
            )],
        ),
        SpellMode {
            text: "Return up to two target permanent cards from your graveyard to your hand.",
            targets: TargetPlan::up_to(2, TargetRule::in_your_graveyard(PERMANENT_KINDS)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
