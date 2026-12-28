pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlocked,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeScaled {
            players: PlayerSet::Opponent,
            filter: SacrificeFilter::LAND,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
