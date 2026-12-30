pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::Suspect {
            subject: Subject::Source,
        },
        Instruction::create_tokens(Card(5329), 1),
    ])],
    ..CardRules::EMPTY
};
