pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Any,
            predicate: &TargetPredicate::OtherThanSource,
        }),
        program: &[
            Instruction::Damage(3),
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
