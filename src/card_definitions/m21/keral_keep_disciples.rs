pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LoyaltyAbilityActivatedOfPlaneswalkerSubtype("Chandra"),
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(PlayerSet::Opponent, 1)],
    }],
    ..CardRules::EMPTY
};
