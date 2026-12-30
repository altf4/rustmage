pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Charge Them",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                2,
                0,
            )],
        ),
        SpellMode::untargeted(
            "Befriend Them",
            &[Instruction::create_tokens(Card::from_catalogue_id(5324), 2)],
        ),
    ]),

    ..CardRules::EMPTY
};
