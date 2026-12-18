pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksOrBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileTopLibrary {
            players: PlayerSet::Opponent,
            amount: AmountValue::Fixed(2),
        }],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
