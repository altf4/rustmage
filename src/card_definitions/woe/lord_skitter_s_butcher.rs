pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Create a 1/1 black Rat creature token with \"This token can't block.\"",
            &[Instruction::create_tokens(Card(5323), 1)],
        ),
        SpellMode::untargeted(
            "You may sacrifice another creature. If you do, scry 2, then draw a card.",
            &[
                Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 2),
                Instruction::scry(2),
                Instruction::draw(1),
            ],
        ),
        SpellMode::untargeted(
            "Creatures you control gain menace until end of turn.",
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::MENACE,
            )],
        ),
    ])])],
    ..CardRules::EMPTY
};
