pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Attacking,
        }),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::Creatures(&[CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::ANY
                }]),
                predicates: &[TargetPredicate::WithoutSubtype("Human")],
                effect: BattlefieldGroupEffect::Grant(Keywords::TRAMPLE),
            },
        ],
    ),
    ..CardRules::EMPTY
};
