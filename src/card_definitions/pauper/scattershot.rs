pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Damage(1)]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::copy_spell(
            SpellCopyCount::EarlierSpellsThisTurn,
        )],
    }],
    ..CardRules::EMPTY
};
