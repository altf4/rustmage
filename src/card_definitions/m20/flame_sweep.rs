const NONFLYING: BattlefieldFilter = BattlefieldFilter {
    without: Keywords::FLYING,
    ..BattlefieldFilter::CREATURE
};
const OPPOSING: BattlefieldFilter = BattlefieldFilter {
    relation: CastRelation::Opponent,
    without: Keywords::NONE,
    ..NONFLYING
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::Matching(&[NONFLYING, OPPOSING]),
            AmountValue::Fixed(2),
        )],
    ),
    ..CardRules::EMPTY
};
