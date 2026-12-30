// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::attacks(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 0, 0, 3, 3, 0]),
            quality: &ManaQuality::THROUGH_TURN,
        },
    )])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
