pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CounterUnlessPayScaled {
            amount: AmountValue::Stat(StatValue::GraveyardCards),
            exile: false,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Madness,
        targets: TargetPlan::NONE,
        program: &[Instruction::OfferMadnessCast(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 0,
        })],
    }],
    ..CardRules::EMPTY
};
