pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::Colors(2 | 4)]),
            1,
            false,
        ))],
    }],
    ..CardRules::EMPTY
};
