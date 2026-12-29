// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageControlled {
            players: Some(PlayerSet::Opponent),
            controllers: PlayerSet::Opponent,
            kinds: 1,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
