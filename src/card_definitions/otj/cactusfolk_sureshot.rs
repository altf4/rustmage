pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_OTHER_CREATURES,
                predicates: &[TargetPredicate::PowerAtLeast(4)],
                effect: BattlefieldGroupEffect::Grant(Keywords::TRAMPLE.union(Keywords::HASTE)),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
