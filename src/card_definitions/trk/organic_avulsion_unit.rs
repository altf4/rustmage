// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::affect_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::YOURS
            }]),
            BattlefieldGroupEffect::GrantAbilities(Keywords::MENACE),
        )],
    )],
    ..CardRules::EMPTY
};
