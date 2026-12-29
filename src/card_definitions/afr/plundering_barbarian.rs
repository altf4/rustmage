pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Smash the Chest",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode::untargeted(
            "Pry It Open",
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        ),
    ])])],

    ..CardRules::EMPTY
};
