pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(9595), 2),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::WithoutSubtype("Angel")],
                effect: BattlefieldGroupEffect::GrantUntilNextTurn(Keywords::INDESTRUCTIBLE),
            },
        ],
    ),
    ..CardRules::EMPTY
};
