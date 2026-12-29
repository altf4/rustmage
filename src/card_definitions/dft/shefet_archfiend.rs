// Complete printed behavior reviewed against full pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::grow_group(
        BattlefieldGroup::OTHER_CREATURES,
        -2,
        -2,
    )])],
    activated: &[ActivatedAbility::cycling(generic(2))],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
