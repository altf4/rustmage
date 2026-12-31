pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacks,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::Subtype("Warrior")],
            effect: BattlefieldGroupEffect::Grant(Keywords::MENACE),
        }],
    )],
    ..CardRules::EMPTY
};
