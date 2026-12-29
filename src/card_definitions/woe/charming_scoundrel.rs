pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Discard a card, then draw a card.",
            &[Instruction::discard(1), Instruction::draw(1)],
        ),
        SpellMode::untargeted(
            "Create a Treasure token.",
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
        SpellMode {
            text: "Create a Wicked Role token attached to target creature you control.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::CreateRole {
                token: Card(5248),
                subject: Subject::Targets,
            }],
        },
    ])])],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
