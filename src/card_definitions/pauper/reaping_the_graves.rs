pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1)),
        &[Instruction::RETURN_TO_HAND],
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
