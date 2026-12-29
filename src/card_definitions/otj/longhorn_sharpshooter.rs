pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesPlotted,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(2)],
    }],
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
