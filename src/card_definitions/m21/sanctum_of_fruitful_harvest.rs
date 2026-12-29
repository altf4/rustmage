const SHRINES: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Shrine"),
    ..CountFilter::controlled(0)
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_FIRST_MAIN,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddManaChosenScaled {
            players: PlayerSet::Controller,
            amount: SHRINES,
        }],
    }],
    ..CardRules::EMPTY
};
