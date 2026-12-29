pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Take Down deals 4 damage to target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::damage(4)],
        },
        SpellMode {
            text: "Take Down deals 1 damage to each creature with flying.",
            targets: TargetPlan::NONE,
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                },
            }],
        },
    ]),
    ..CardRules::EMPTY
};
