pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::modal(&[
        SpellMode {
            text: "Brave the Stench",
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::grow(Subject::Targets, -1, -1)],
        },
        SpellMode::untargeted(
            "Search the Body",
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        ),
    ])])],

    ..CardRules::EMPTY
};
