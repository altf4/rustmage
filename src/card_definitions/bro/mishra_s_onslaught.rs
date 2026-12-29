pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Create two Soldiers",
            &[Instruction::create_tokens(Card::from_catalogue_id(6973), 2)],
        ),
        SpellMode::untargeted(
            "Give your creatures +2/+0",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                2,
                0,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
