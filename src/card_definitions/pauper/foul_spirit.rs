pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeScaled {
            players: PlayerSet::Controller,
            filter: SacrificeFilter::LAND,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
