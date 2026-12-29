const OWN_GRAVEYARD: TargetRule = TargetRule::in_your_graveyard(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::Filtered {
            base: &OWN_GRAVEYARD,
            predicate: &TargetPredicate::HasKicker,
        }),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
