pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Deal 1 damage to each creature without flying.",
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES_WITHOUT_FLYING,
                AmountValue::Fixed(1),
            )],
        ),
        SpellMode::untargeted(
            "Deal 1 damage to each creature with flying.",
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                    exile_if_dies: None,
                },
            }],
        ),
    ]),
    ..CardRules::EMPTY
};
