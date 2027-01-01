pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Intimidate],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black],
                ))],
                1,
            ),
            Instruction::create_tokens(Card::from_catalogue_id(19706), 1),
        ],
    )],
    ..CardRules::EMPTY
};
