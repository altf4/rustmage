pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
        }),
        &[Instruction::prevent_blocking(Subject::Targets)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::copy_spell(
            SpellCopyCount::EarlierSpellsThisTurn,
        )],
    }],
    ..CardRules::EMPTY
};
