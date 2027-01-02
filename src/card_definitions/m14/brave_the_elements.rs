pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseColor,
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::Colors(colors::WHITE)],
                effect: BattlefieldGroupEffect::GrantChosenColorProtection,
            },
        ],
    ),
    ..CardRules::EMPTY
};
