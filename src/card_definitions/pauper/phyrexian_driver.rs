pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::grow_group(
        BattlefieldGroup::Creatures(&[CreatureFilter {
            other: true,
            subtype: Some("Mercenary"),
            ..CreatureFilter::ANY
        }]),
        1,
        1,
    )])],
    ..CardRules::EMPTY
};
