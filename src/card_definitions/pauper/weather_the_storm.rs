pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(3)]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::copy_spell(
            SpellCopyCount::EarlierSpellsThisTurn,
        )],
    }],
    ..CardRules::EMPTY
};
