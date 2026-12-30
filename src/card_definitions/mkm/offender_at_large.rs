pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrTurnsFaceUp,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[Instruction::grow(Subject::Targets, 2, 0)],
    }],
    extras: &CardExtras {
        disguise_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
