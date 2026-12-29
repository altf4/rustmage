pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Creatures you control get +2/+0 until end of turn.",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                2,
                0,
            )],
        ),
        SpellMode::untargeted(
            "Create two 1/1 red Goblin creature tokens.",
            &[Instruction::create_tokens(Card(5324), 2)],
        ),
    ]),
    ..CardRules::EMPTY
};
