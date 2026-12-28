pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::EnsureArmy {
                player: PlayerSet::Controller,
                token: Card(15270),
            },
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                subtype: &["Orc"],
                remember: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
