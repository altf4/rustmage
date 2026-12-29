pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay(CounterSubject::Targets, 2)],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::copy_spell(
            SpellCopyCount::EarlierSpellsThisTurn,
        )],
    )],
    ..CardRules::EMPTY
};
