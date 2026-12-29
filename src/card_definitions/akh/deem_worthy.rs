// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(7)]),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Red],
    ))],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::may(1), Instruction::damage(2)],
    }],
    ..CardRules::EMPTY
};
