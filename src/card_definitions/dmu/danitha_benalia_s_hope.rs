pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE
        .union(Keywords::VIGILANCE)
        .union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayDeployAttachmentToSource,
    ])],
    ..CardRules::EMPTY
};
