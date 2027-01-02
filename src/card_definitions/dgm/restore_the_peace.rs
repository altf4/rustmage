pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::DealtDamage],
            effect: BattlefieldGroupEffect::ReturnToHand,
        }],
    ),
    ..CardRules::EMPTY
};
