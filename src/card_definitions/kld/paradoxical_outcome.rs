pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(
            0,
            usize::MAX,
            TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::YOURS
                }),
                predicate: &TargetPredicate::Nontoken,
            },
        ),
        &[
            Instruction::all_targets(TargetMove::HandCountedForController),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};
