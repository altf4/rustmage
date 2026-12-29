pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouAttack,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ensure_army(Card::GoblinArmyToken),
            Instruction::amass(&["Goblin"], 2),
        ],
    }],
    ..CardRules::EMPTY
};
