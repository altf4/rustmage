pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[
            Instruction::Destroy,
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::OPPOSING_CREATURES,
                predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
