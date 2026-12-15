pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::OtherControlledPermanentsManaValueAtLeast(3),
        )],
    }],
    extras: &CardExtras {
        companion: Some(CompanionCondition::MinimumNonlandManaValue(3)),
        cost_alternatives: &[
            ManaCost {
                colored: [0, 1, 0, 0, 1, 0],
                generic: 3,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 2, 0],
                generic: 3,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
