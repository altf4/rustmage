// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::tap(&[Instruction::damage_players(
        PlayerSet::Each,
        1,
    )])],
    ..CardRules::EMPTY
};
