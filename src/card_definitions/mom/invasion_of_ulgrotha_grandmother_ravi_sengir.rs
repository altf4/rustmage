pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Any,
            predicate: &TargetPredicate::OtherThanSource,
        }),
        program: &[Instruction::damage(3), Instruction::gain_life(3)],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
