pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::WithoutSubtype("Warrior"),
            },
        ),
        program: &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
