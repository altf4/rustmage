const OUTLAWS: Instruction = Instruction::AffectBattlefieldGroup {
    group: BattlefieldGroup::CREATURES,
    predicates: &[TargetPredicate::Outlaw],
    effect: BattlefieldGroupEffect::Damage {
        amount: AmountValue::Fixed(2),
        players: GroupDamagePlayers::None,
        target_amount: 0,
        exile_if_dies: None,
    },
};
const OTHERS: Instruction = Instruction::AffectBattlefieldGroup {
    group: BattlefieldGroup::CREATURES,
    predicates: &[TargetPredicate::NonOutlaw],
    effect: BattlefieldGroupEffect::Damage {
        amount: AmountValue::Fixed(2),
        players: GroupDamagePlayers::None,
        target_amount: 0,
        exile_if_dies: None,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Deal 2 damage to each outlaw creature", &[OUTLAWS]),
        SpellMode::untargeted("Deal 2 damage to each non-outlaw creature", &[OTHERS]),
        SpellMode::untargeted(
            "Deal 2 damage to each outlaw, then each non-outlaw creature",
            &[OUTLAWS, OTHERS],
        ),
    ]),
    mode_costs: Some(&[generic(1), generic(1), generic(2)]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
