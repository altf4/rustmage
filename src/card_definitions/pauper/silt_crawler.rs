pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_LANDS,
        BattlefieldGroupEffect::Tap,
    )])],
    ..CardRules::EMPTY
};
