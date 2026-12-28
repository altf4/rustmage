pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(3)),
            Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
