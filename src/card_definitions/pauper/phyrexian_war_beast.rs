pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SacrificeScaled {
                players: PlayerSet::Controller,
                filter: SacrificeFilter::LAND,
                amount: AmountValue::Fixed(1),
            },
            Instruction::damage_players(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
