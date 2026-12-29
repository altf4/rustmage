pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(4 | 8),
            predicate: &TargetPredicate::ManaValueAtMostSourcePower,
        }),
        program: &[Instruction::ExileTargetCopyCastFree],
    }],
    extras: &CardExtras {
        prototype: Some(Card(6953)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
