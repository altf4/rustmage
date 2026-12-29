pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::may_pay(&[ResolutionCost::mana(ManaCost::BLACK)], 1),
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
