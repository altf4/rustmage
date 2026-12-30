pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::grow_group(
        BattlefieldGroup::Creatures(&[CreatureFilter {
            subtype: Some("Spirit"),
            attacking: true,
            ..CreatureFilter::ANY
        }]),
        1,
        0,
    )])],
    ..CardRules::EMPTY
};
