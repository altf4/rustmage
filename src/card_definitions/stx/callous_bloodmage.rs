pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Create a Pest",
            &[Instruction::create_tokens(Card::from_catalogue_id(8985), 1)],
        ),
        SpellMode::untargeted(
            "Draw and lose life",
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
        SpellMode {
            text: "Exile a graveyard",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
        },
    ])])],
    ..CardRules::EMPTY
};
