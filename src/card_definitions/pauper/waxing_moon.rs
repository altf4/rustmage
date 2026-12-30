pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Werewolf"),
            },
        ),
        &[
            Instruction::TransformTarget,
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::TRAMPLE),
        ],
    ),
    ..CardRules::EMPTY
};
