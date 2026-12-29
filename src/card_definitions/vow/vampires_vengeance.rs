pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AffectBattlefieldGroup {
                filters: &[BattlefieldFilter::CREATURE],
                predicates: &[TargetPredicate::WithoutSubtype("Vampire")],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(2),
                    players: None,
                    target_amount: 0,
                },
            },
            Instruction::create_tokens(Card::from_catalogue_id(5346), 1),
        ],
    ),
    ..CardRules::EMPTY
};
