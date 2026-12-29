pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageControlled {
            players: None,
            controllers: PlayerSet::EventPlayer,
            kinds: 1,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
