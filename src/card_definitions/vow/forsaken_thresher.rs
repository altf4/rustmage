pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_FIRST_MAIN,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::any_color(1))],
    }],
    ..CardRules::EMPTY
};
