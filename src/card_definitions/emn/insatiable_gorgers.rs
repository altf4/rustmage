pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttacksEachCombat],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Red],
        ))],
    )],
    ..CardRules::EMPTY
};
