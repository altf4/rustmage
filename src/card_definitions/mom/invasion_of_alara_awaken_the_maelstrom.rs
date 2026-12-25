pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 7,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileUntilNonlandsCastOneThenHand {
            count: printed_nonzero!(2),
            maximum_mana_value: 4,
        }],
    }],
    ..CardRules::EMPTY
};
