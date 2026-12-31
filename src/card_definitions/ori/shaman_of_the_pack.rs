const ELVES: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Elf"),
    ..CountFilter::controlled(0)
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::LoseLife(PlayerSet::Targeted, ELVES)],
    }],
    ..CardRules::EMPTY
};
