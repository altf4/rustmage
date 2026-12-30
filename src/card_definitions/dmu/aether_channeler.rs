pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Create a 1/1 white Bird creature token with flying.",
            &[Instruction::create_tokens(Card::from_catalogue_id(5237), 1)],
        ),
        SpellMode {
            text: "Return another target nonland permanent to its owner's hand.",
            targets: one(TargetRule::Object(ObjectTarget {
                other: true,
                nonland: true,
                ..ObjectTarget::ANY
            })),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode::untargeted("Draw a card.", &[Instruction::draw(1)]),
    ])])],
    ..CardRules::EMPTY
};
