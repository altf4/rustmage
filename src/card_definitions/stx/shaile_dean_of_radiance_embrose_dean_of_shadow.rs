pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    activated: &[ActivatedAbility::tap(&[
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::EnteredUnderYourControlThisTurn],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
                remember: false,
            },
        },
    ])],
    ..CardRules::EMPTY
};
