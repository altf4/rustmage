pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::tap(&[Instruction::grant_group(
        BattlefieldGroup::YOUR_CREATURES,
        Keywords::HASTE,
    )])],
    ..CardRules::EMPTY
};
