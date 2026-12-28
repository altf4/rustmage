pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeScaled {
            players: PlayerSet::Each,
            filter: SacrificeFilter {
                tokens: Some(false),
                ..SacrificeFilter::CREATURE
            },
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
