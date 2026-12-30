pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
        ))],
    }],
    ..CardRules::EMPTY
};
