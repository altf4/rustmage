// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::YOUR_CREATURE),
        &[
            Instruction::DistributeCounters {
                total: AmountValue::Fixed(2),
                kind: CounterKind::PlusOne,
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::HasAnyCounter],
                effect: BattlefieldGroupEffect::Grant(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
            },
        ],
    ),
    extras: &CardExtras {
        harmonize_cost: Some(ManaCost {
            generic: 4,
            colored: [0, 0, 0, 0, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
