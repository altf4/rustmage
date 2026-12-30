const OTHERS_ATTACKING: CreatureFilter = CreatureFilter {
    attacking: true,
    ..CreatureFilter::OTHER_YOURS
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::grow_group(BattlefieldGroup::Creatures(&[OTHERS_ATTACKING]), 1, 1),
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Creatures(&[OTHERS_ATTACKING]),
            predicates: &[TargetPredicate::Colors(colors::RED)],
            effect: BattlefieldGroupEffect::Grant(Keywords::TRAMPLE),
        },
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Creatures(&[OTHERS_ATTACKING]),
            predicates: &[TargetPredicate::Colors(colors::WHITE)],
            effect: BattlefieldGroupEffect::UNTAP,
        },
    ])],
    ..CardRules::EMPTY
};
