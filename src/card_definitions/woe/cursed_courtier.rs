pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateRole {
        token: Card(5263),
        subject: Subject::Source,
    }])],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
